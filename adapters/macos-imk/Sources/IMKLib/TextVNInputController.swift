// SPDX-License-Identifier: GPL-3.0-or-later
//! TextVNInputController — IMKInputController subclass (P2-1 §3–§7).
//!
//! Key flow (P2-1 §5) — mọi bước đều fail-open (lỗi → return false = PASS):
//! 0. Marker injected → return false (chống loop — P2-2 §6).
//! 1. Cmd/Option+chord hệ thống → return false (B6).
//! 2. flagsChanged → ghi modifier state (toggle Ctrl+Shift+Space) → false.
//! 3. `KeyTranslator.translate` (UCKeyTranslate theo layout user).
//! 4. Context từ FieldDetect cache (không AX query đồng bộ — MAC-031).
//! 5. Strategy qua `ime_strategy_resolve` (không viết lại thuật toán — P2-3 §5).
//! 6. `ime_session_key` (session) → `SessionCmd` → `SessionExecutor` (nơi duy nhất sửa text).
//! 7. Mọi lỗi Swift → return false (S4 fail-open).
//!
//! 1 engine instance / process, main thread duy nhất (P0-2 §3).

import AppKit
import Carbon.HIToolbox
import CoreBridge
import CTextVNFFI // ime_context_v1 / ime_strategy_resolve dùng trực tiếp (MAC-032)
import Foundation
import InputMethodKit

/// Marker gắn vào CGEvent tự bơm — `handle()` loại phím có marker này (P2-2 §6).
public enum InjectedMarker {
    /// Giá trị bất kỳ nhưng cố định cho cả IMK + tap module.
    public static let userData: Int64 = 0x5458_564E // "TXVN"
}

/// `@objc(TextVNInputController)` (review R1 F10): IMKServer instantiate
/// controller qua `NSClassFromString` với tên trong Info.plist
/// `InputMethodServerControllerClass` — Swift class không có tên ObjC tường
/// minh resolve thành tên mangled `IMKLib.TextVNInputController` → IM
/// **không bao giờ** được tạo. Pitfall kinh điển IMK+Swift.
@objc(TextVNInputController)
public final class TextVNInputController: IMKInputController, IpcClientDelegate {
    // ------------------------------------------------------------- state

    /// Engine optional: chỉ `nil` khi ABI lệch lib (P0-2 §5 — doctor cảnh báo);
    /// mọi phím PASS khi nil — IMK không bao giờ crash vì engine hỏng (S4).
    private let engine: ImeEngine?
    private let translator = KeyTranslator()
    private let marked = MarkedState()
    private let fieldDetect = FieldDetect()
    private lazy var ipc = IpcClient()

    /// Caps IMK v1 (P2-1 §1): PREEDIT | FIELD_DETECT | SELECTION.
    /// `IME_CAP_INJECT_VK` **không** tự nhận — chỉ khi spike MAC-004 chứng minh
    /// cơ chế xóa (a)/(b)/(c); ở đây cơ chế (a) deleteBackward luôn có sẵn nên
    /// BackspaceType vẫn chạy được mà không cần inject VK.
    static let imkCaps: UInt32 = FFI.capPreedit | FFI.capFieldDetect | FFI.capSelection
    private let caps: UInt32 = TextVNInputController.imkCaps

    /// Trạng thái bật/tắt: toàn cục + override per-app từ Snapshot/StateUpdate
    /// (P0-3 §4). Offline = giữ giá trị cuối. R2-44: MỘT trạng thái cho cả tiến
    /// trình IMK (`ViStateStore.shared`) — mỗi app client có controller riêng, toggle
    /// lúc TextVN.app không chạy phải áp cho mọi app, không chỉ app đang gõ.
    private var viState: ViState {
        get { ViStateStore.shared.state }
        set { ViStateStore.shared.state = newValue }
    }
    /// IPC của controller này đã nhận Snapshot (server đang chạy) — chỉ đổi trên main.
    private var ipcOnline = false
    /// R2-43: strategy qua FFI + preset appdb đi kèm bundle, cache theo app/field.
    private static let strategyResolver = StrategyResolver(
        appdb: StrategyResolver.loadBundledAppdb(),
        caps: TextVNInputController.imkCaps
    )
    /// Trạng thái theo dõi tổ hợp Ctrl+Shift tap (như Windows & Linux)
    private var modTap = MacModifierTap()
    /// SF-16 (cutover): session CÓ engine điều khiển gõ — nil = session lỗi ABI (fail-open pass-through).
    /// SF-23a-3: mã gõ cũ (`ime_key` + `ApplyReplace` + shadow) đã xoá — session là đường DUY NHẤT (G22).
    var sessionDriver: SessionDriver? {
        didSet { configureSessionDriver() }
    }
    /// SF-16: thực thi lệnh session lên client — dùng CHUNG `MarkedState` với mã cũ (nhánh riêng adapter vẫn thấy marked).
    lazy var sessionExec = SessionExecutor(marked: marked)
    /// SF-16c: timer do session hẹn (`IME_SCMD_TIMER_START` id ⇒ `Timer` native).
    private var sessionTimers: [UInt32: Timer] = [:]
    /// SF-16c: mục bảng Trợ lý do session cấp (`IME_SCMD_ASSIST_SHOW`) — chọn ⇒ `IME_SEV_ASSIST_ACTION`.
    private(set) var sessionAssist: [String] = []
    /// EMOJI-6d: bảng emoji inline do session cấp (`IME_SCMD_EMOJI_INLINE_SHOW`) — chọn ⇒ `IME_SEV_EMOJI_ACCEPT`.
    private(set) var sessionEmojiInline: [String] = []
    private var sessionEmojiSelected: Int = 0
    /// SF-16c: kill-switch Trợ lý (D20) đã báo session gần nhất (nil = chưa báo).
    private var sessionAssistOn: Bool?
    /// Session đang điều khiển gõ (SF-16) — nhánh Trợ lý / chữ mờ của mã cũ nhường cho session.
    var sessionDrives: Bool { sessionDriver?.isActive == true }
    /// Test (XCTest lái `handle(NSEvent)` thật, không cần IMKServer/TIS): target thay client IMK.
    var testTarget: TextTarget?
    /// Test: app id thay cho tiến trình client (frontmost của runner CI không xác định).
    var testAppID: String?

    /// Secure Input mode — đọc mỗi keyDown (Carbon, rẻ) để bịt khoảng trễ của
    /// cache FieldDetect trước khi async AX gather xong (S8).
    private var secureMode = false

    /// Vòng 15 (BUG-05): `non_preedit` từ config.json — bật thì strategy
    /// Preedit bị thay bằng BackspaceType (gõ không gạch chân). Mặc định
    /// `false` khi khoá thiếu (giữ hành vi gạch chân). R2-49: đọc ngay khi tạo
    /// controller và mỗi lần app được focus, không chỉ khi nhận ConfigReload.
    private var nonPreedit = false

    /// Cấu hình Trợ lý ngữ pháp (AS-060 / P4-6)
    private var assistSettings: AssistSettings = AssistSettings()
    /// Candidate panel của IMK cho Mode 1 (Highlight)
    private var candidatePanel: IMKCandidates?
    /// P12: Bảng chọn Emoji nhẹ (non-activating NSPanel + Apple Color Emoji).
    private lazy var emojiPickerPanel: EmojiPickerPanel = {
        let panel = EmojiPickerPanel()
        // SF-7: bộ chọn dùng chung tìm/MRU qua engine của controller.
        panel.engineProvider = { [weak self] in self?.engine }
        panel.onSelectGlyph = { [weak self] glyph in
            guard let self = self else { return }
            // MRU + Dream RSI đã ghi trong bộ chọn dùng chung — chỉ chèn (không đếm hai lần).
            if let sender = self.client(), let target = self.clientTarget(sender) {
                target.insert(glyph, replacementRange: .notFound)
            }
        }
        return panel
    }()
    /// Mặc định khi config chưa nạp — cùng trị số Windows (`PANEL_IDLE_MS`) và Linux
    /// (`LC_ASSIST_IDLE_MS`), = `textvn_config::ASSIST_IDLE_MS_DEFAULT`.
    /// (Timer dừng gõ của Trợ lý do session hẹn — SF-16c `IME_SCMD_TIMER_START`.)
    static let assistIdleSeconds: TimeInterval = 1.0

    /// R2-134: phần chữ Tab SẼ nối thêm (xem trước dự đoán) đang hiện trong bảng
    /// ứng viên khi không có gợi ý trợ lý — `nil` = không hiện. Do session cấp qua `IME_SCMD_GHOST`.
    private var predictionPreview: String?

    // R2-106: phím chuyển CỐ ĐỊNH Ctrl+Shift (tap) / Ctrl+Shift+Space như Windows/Linux.
    // Vòng 16 (B3) từng thực thi `switch_key` Alt+Z/Caps Lock riêng trên macOS — lệch
    // parity, và Caps Lock không chặn được trạng thái chữ hoa của hệ thống. Khoá
    // `switch_key` cũ trong config.json (nếu có) bị bỏ qua: Ctrl+Shift luôn hoạt động.

    public override init(server: IMKServer!, delegate: Any!, client: Any!) {
        // Config user trước; hỏng → engine default. Không bao giờ để IMK chết
        // vì config (S4, P0-3 §1.3). ABI lệch → engine nil, mọi phím PASS.
        let cfgData = Self.loadConfig()
        let engine: ImeEngine?
        // R2-44: engine KHÔNG gate theo `config.enabled` — ViState/ctx.enabled là cổng
        // duy nhất, nếu không Ctrl+Shift không bật lại được khi TextVN.app không chạy.
        if let cfg = cfgData, let e = try? ImeEngine(configJSON: Self.engineConfig(cfg)) {
            engine = e
        } else {
            engine = try? ImeEngine(configJSON: nil)
            if engine == nil {
                Diagnostics.log("FATAL: engine ABI mismatch — all keys will PASS")
            } else {
                Diagnostics.log("config rejected — engine running defaults")
            }
        }
        self.engine = engine
        if let e = engine {
            MacSpellProvider.shared.register(with: e)
        }
        self.nonPreedit = Self.configNonPreedit(in: cfgData)
        self.assistSettings = Self.configAssist(in: cfgData)
        if let s = server {
            self.candidatePanel = IMKCandidates(server: s, panelType: kIMKSingleRowSteppingCandidatePanel)
        }
        // Toggle khởi tạo theo `config.enabled` (bản cũ hardcode `true`): khi
        // config tắt VN, hotkey Ctrl+Shift+Space bị lệch một nhịp (bật → vẫn tắt).
        // Chỉ controller ĐẦU TIÊN của tiến trình khởi tạo; sau đó giữ trạng thái
        // chung (có thể đã toggle lúc offline — R2-44).
        ViStateStore.shared.seedIfNeeded(globalEnabled: Self.configEnabled(in: cfgData) ?? true)
        super.init(server: server, delegate: delegate, client: client)
        if Self.sessionDriveEnabled {
            sessionDriver = SessionDriver(config: cfgData.map(Self.engineConfig))
        }
        Diagnostics.log(sessionDriver?.isActive == true ? "SF-16: session drives" : "SF-16: session unavailable — pass-through")
        Diagnostics.log("controller init — caps=\(caps)")
        ipc.delegate = self
        ipc.connect()
    }

    deinit {
        ipc.disconnect()
    }

    // ------------------------------------------------------------- lifecycle

    /// Client focus → (P2-1 §3): ensure instance, ipc snapshot, detect field.
    public override func activateServer(_ sender: Any!) {
        super.activateServer(sender)
        marked.clear()
        resetEngine(focusIn: true)
        // R2-49: config.json có thể đổi lúc TextVN.app không chạy (không có ConfigReload).
        nonPreedit = Self.configNonPreedit(in: Self.loadConfig())
        assistSettings = Self.configAssist(in: Self.loadConfig())
        candidatePanel?.hide()
        // Vòng 16 (audit B2): focus = thời điểm an toàn để nối lại IPC nếu lần
        // trước violation/timeout (connect() idempotent — guard fd/timer).
        ipc.connect()
        resetModifierTap()
        // B7: làm ấm/refresh FieldContext ngay khi activate (có AX timeout +
        // gather-guard). Kết quả không dùng trực tiếp -> gán `_` cho rõ ý định.
        _ = gatherContext(from: sender, force: true)
        Diagnostics.log("activateServer pid=\(Self.clientPid(sender))")
    }

    /// Mất focus → commit-before-hide (B13) + reset (P2-1 §3).
    public override func deactivateServer(_ sender: Any!) {
        commitBeforeHide(sender)
        resetEngine()
        persistStyleProfile()
        resetModifierTap()
        candidatePanel?.hide()
        emojiPickerPanel.hide()
        Diagnostics.log("deactivateServer — committed-before-hide (B13)")
        super.deactivateServer(sender)
    }

    public override func commitComposition(_ sender: Any!) {
        commitBeforeHide(sender)
        resetEngine()
        resetModifierTap()
        candidatePanel?.hide()
        emojiPickerPanel.hide()
        Diagnostics.log("commitComposition — committed-before-hide")
        super.commitComposition(sender)
    }

    /// Client đóng app → commit + reset. IMKInputController không có `didClose(_:)`
    /// — hook đúng là `inputControllerWillClose()` (MAC-032).
    public override func inputControllerWillClose() {
        commitBeforeHide(client())
        resetEngine()
        resetModifierTap()
        candidatePanel?.hide()
        super.inputControllerWillClose()
    }

    public override func menu() -> NSMenu! {
        // Menu do TextVN.app quản — IMK không thêm mục riêng (P2-4 §1).
        return nil
    }

    // ------------------------------------------------------------- key flow

    public override func recognizedEvents(_ sender: Any!) -> Int {
        Int(NSEvent.EventTypeMask([.keyDown, .flagsChanged]).rawValue)
    }

    public override func handle(_ event: NSEvent!, client sender: Any!) -> Bool {
        return handleKey(event, client: sender)
    }

    /// Loop guard: phím tự inject (P2-2 §6).
    static func isInjected(_ event: NSEvent) -> Bool {
        guard let cg = event.cgEvent else { return false }
        return cg.getIntegerValueField(.eventSourceUserData) == InjectedMarker.userData
    }

    private func handleKey(_ event: NSEvent!, client sender: Any!) -> Bool {
        guard let event else { return false }
        guard event.type == .keyDown || event.type == .flagsChanged else { return false }

        // 0. Loop guard: phím tự inject (P2-2 §6).
        if Self.isInjected(event) {
            return false
        }
        // Vòng 43 (Pass D2 F3): ConfigReload đã hoãn — áp ngay khi marked rỗng.
        if pendingConfigReload, marked.isEmpty {
            pendingConfigReload = false
            applyConfigReload(version: 0)
        }

        // 2. flagsChanged — cập nhật modifier và phát hiện tổ hợp Ctrl+Shift tap (chuẩn macOS/Windows)
        //    cũng như standalone Ctrl tap (chốt từ / khôi phục gõ sai).
        if event.type == .flagsChanged {
            let flags = event.modifierFlags
            let isCtrl = flags.contains(.control)
            let isShift = flags.contains(.shift)
            let hasAltOrCmd = flags.contains(.option) || flags.contains(.command)
            let now = ProcessInfo.processInfo.systemUptime
            let outcome = modTap.flagsChanged(isCtrl: isCtrl, isShift: isShift,
                                              hasAltOrCmd: hasAltOrCmd, now: now)
            switch outcome {
            case .toggle: _ = toggleVietnamese(sender)
            case .ctrlTap: handleCtrlTap(sender)
            case .none: break
            }
            return false
        }

        modTap.otherKey()

        let mods = KeyTranslator.modifiers(event.modifierFlags)

        // 1a. Hỗ trợ Undo 1 bước khi bấm Cmd+Z ngay sau khi auto-fix (AS-060 / P4-6)
        if Self.isCmdZ(mods: mods, keyCode: event.keyCode) {
            // SF-16c: hoàn tác 1 bước là luật session (`undo_key` Cmd+Z, cửa sổ, D12 trên chữ trước caret).
            if let drv = sessionDriver, drv.isActive,
               let target = clientTarget(sender),
               let vk = KeyMapMacGenerated.canonicalVK(UInt32(event.keyCode)) {
                let now = Self.nowMs(ProcessInfo.processInfo.systemUptime)
                sendSurrounding(drv, target: target, nowMs: now)
                if let cmds = drv.key(down: true, vk: vk, ch: 0, mods: mods, nowMs: now),
                   runSession(cmds, target: target) == true {
                    return true
                }
            }
            return false
        }

        // 1b. Chord hệ thống (Cmd bất kỳ khác, Ctrl+phím khác Space toggle) → B6.
        // Cmd+←, Cmd+Z, Cmd+V… đổi con trỏ/text mà engine không thấy: chốt từ đang
        // gõ (marked → text thật) và quên nó, như TSF — giữ lại thì phím dấu kế
        // tiếp xoá `owned` ký tự ở vị trí mới (BackspaceType) hoặc đè marked.
        if mods & FFI.modMeta != 0 {
            finishWordBeforeChord(sender)
            return false
        }

        // Toggle EN/VN: Ctrl+Shift+Space (P2-6 MAC-018; ADR-011 cho CapsLock mode).
        // So MASK (bỏ bit Caps/Fn) — Caps Lock bật vẫn toggle được; so bằng `==`
        // làm hotkey chết khi CapsLock on. Linux so mask y hệt (`engine.cpp` §3).
        let isToggleChord = Self.isToggleChord(mods: mods, keyCode: event.keyCode)
        if isToggleChord {
            modTap.otherKey()
            return toggleVietnamese(sender)
        }

        // P12: Ctrl+Option+E (Ctrl+Alt+E) mở/đóng Bảng Emoji nhẹ (không cướp focus).
        if event.type == .keyDown, Self.isEmojiPickerChord(mods: mods, keyCode: event.keyCode) {
            modTap.otherKey()
            finishWordBeforeChord(sender)
            if emojiPickerPanel.isVisible {
                emojiPickerPanel.hide()
            } else {
                emojiPickerPanel.show(at: nil)
            }
            return true
        }
        if event.type == .keyDown, emojiPickerPanel.isVisible {
            // Phím tắt hệ thống (Cmd+Tab, Cmd+C, Ctrl+...): đóng bảng Emoji và trả phím cho OS/app.
            if (mods & (FFI.modCtrl | FFI.modAlt | FFI.modMeta)) != 0 {
                emojiPickerPanel.hide()
                return false
            }
            let shift = (mods & FFI.modShift) != 0
            switch emojiPickerPanel.handleKey(
                keyCode: event.keyCode,
                chars: event.characters,
                shift: shift
            ) {
            case .redraw, .close:
                break
            case let .commit(glyph):
                // MRU + Dream RSI đã ghi trong bộ chọn dùng chung (SF-7) — chỉ chèn.
                if let target = clientTarget(sender) {
                    target.insert(glyph, replacementRange: .notFound)
                }
            }
            return true
        }

        // OP-007 (P5 §7.4) · R2-139: chord Ctrl+Shift+F9 chuyển mã vùng bôi đen —
        // như Windows (`key_event.rs`), chạy TRƯỚC nhánh chord hệ thống. Không
        // (R2-131/R2-133, như Windows). KHÔNG nuốt khi không có selection:
        // API IMK đồng bộ, nuốt vô ích sẽ chết Mission Control/menu Help —
        // đáng không. Selection đổi được mới nuốt (`performSelectionConvert`).
        if Self.isTranscodeChord(mods: mods, keyCode: event.keyCode) {
            finishWordBeforeChord(sender) // chốt marked = `end_composition` (Windows)
            if performSelectionConvert(sender) {
                return true
            }
            return false // không selection / engine nil ⇒ phím tới app (fail-open)
        }

        // SEL-2b (P0-9 §3): chord Ctrl+Shift+F7 kiểm tra & sửa chính tả/ngữ pháp TOÀN vùng bôi đen —
        // như Windows (`key_event.rs` SEL-3a) và Linux IBus/Fcitx5/Wayland (SEL-4). Cùng luật fail-open với F9:
        // chỉ nuốt khi đọc được vùng chọn; Trợ lý tắt / ô mật khẩu / không vùng chọn ⇒ phím tới app.
        if Self.isSelectionCheckChord(mods: mods, keyCode: event.keyCode) {
            finishWordBeforeChord(sender)
            if performSelectionCheck(sender) {
                return true
            }
            return false
        }

        // Modifier đơn: IMK phát flagsChanged (đã xử lý); keyDown thường không tới đây.
        guard event.type == .keyDown, let keyEvent = translator.translate(event) else {
            return false
        }
        // Key-up: engine không transform (P0-2 §3) — không cần gọi.
        if !keyEvent.keyDown {
            return false
        }
        // Chord Ctrl/Alt không toggle → luôn PASS (B6), sau khi chốt từ đang gõ.
        // MATH-2: chừa phím tắt Math (`Ctrl+Shift+M`, `Ctrl+Alt+M`, `Ctrl+Alt+Space`, `Ctrl+Alt+V`)
        // và lớp AltGr (`Ctrl+Alt[+Shift]+<phím>`) đi qua `sessionDriver` (fail-open nếu session không ăn).
        if keyEvent.isChordSwift() && !Self.isMathSessionChord(keyEvent) {
            finishWordBeforeChord(sender)
            return false
        }

        // 4–5. Context + strategy (không I/O đồng bộ trong handle).
        let context = gatherContext(from: sender, force: false)
        // Secure Input mode là trạng thái HỆ THỐNG, đọc trực tiếp mỗi keyDown
        // (Carbon, không AX) — bịt cửa sổ trước khi async gather điền cache (S8).
        secureMode = IsSecureEventInputEnabled()
        let hint = Self.strategyResolver.strategy(
            appID: context.appID, role: context.role,
            enabled: viState.enabled(for: context.appID),
            secure: context.secure || secureMode
        )
        let effectiveHint = (nonPreedit && hint == OutputStrategy.preedit.rawValue)
            ? OutputStrategy.backspaceType.rawValue
            : hint
        let effectiveCaps = nonPreedit ? (caps & ~FFI.capPreedit) : caps
        let viEnabled = viState.enabled(for: context.appID)
        let appLevelHint = viEnabled ? hint : Self.strategyResolver.strategy(
            appID: context.appID, role: context.role, enabled: true,
            secure: context.secure || secureMode
        )
        // Terminal theo bundle: role AX có thể chưa có (cache trống, iTerm2) — engine vẫn phải
        // biết để không chiếm Tab của shell, không học mật khẩu (R2-151).
        let engineRole = Self.isTerminalApp(context.appID) ? FieldRole.terminal : context.role

        guard let target = clientTarget(sender) else { return false }

        // Self-heal (P2-1 §4) — PHẢI chạy TRƯỚC khi áp lệnh session: app đã tự commit marked
        // (click chuột sang chỗ khác…). Chạy sau thì lệnh session đã tính với từ cũ
        // (`delete_count = owned`) vẫn được áp → `deleteBackward` xoá chữ ở vị trí con trỏ MỚI.
        if marked.text.isEmpty == false, target.markedRange().location == NSNotFound {
            Diagnostics.log("self-heal: marked desync — reset")
            marked.clear()
            resetEngine()
        }

        // R2-131/R2-133: phím tắt trợ lý (Option+Space / Ctrl+Space) là lệnh của session khi
        // session điều khiển — adapter chỉ chuyển phím (đổi Alt+Space thành Ctrl+Space như cũ).
        // MATH-2: tổ hợp AltGr (`Ctrl+Alt[+Shift]`) dùng ký tự gốc (bỏ Control/Option) để core khớp
        // bảng AltGr (`a`, `+`, `<`, `>`, ...) thay vì ký tự điều khiển / Option của macOS.
        let engineKey: KeyEvent
        if keyEvent.isAltSpace() {
            engineKey = keyEvent.asCtrlSpace()
        } else if Self.isCtrlAltMathChord(keyEvent),
                  let baseCh = translator.baseCharacter(for: event.keyCode, mods: keyEvent.mods) {
            engineKey = KeyEvent(
                vk: keyEvent.vk, ch: baseCh, mods: keyEvent.mods,
                keyDown: keyEvent.keyDown, isRepeat: keyEvent.isRepeat,
                isInjected: keyEvent.isInjected
            )
        } else {
            engineKey = keyEvent
        }

        // SF-16 (cutover): session quyết định, adapter chỉ thực thi (G22). Lỗi ABI ⇒ driver tự tắt ⇒
        // fail-open: chốt marked rồi trả phím cho app (mã gõ cũ đã xoá ở SF-23a-3).
        if let drv = sessionDriver, drv.isActive {
            drv.setContext(
                viOn: viEnabled, secure: context.secure || secureMode, role: engineRole, caps: effectiveCaps,
                engineHint: Self.engineHint(viEnabled: viEnabled, resolved: effectiveHint, appLevel: appLevelHint),
                appID: context.appID, strategyHint: hint, nonPreedit: nonPreedit
            )
            let now = Self.nowMs(ProcessInfo.processInfo.systemUptime)
            syncSessionAssist(drv, target: target, nowMs: now)
            // E227: người dùng vừa dừng tay, có thể đã bấm chuột sang chỗ khác trong cùng ô ⇒ quên câu cũ nếu lệch.
            if !(context.secure || secureMode), drv.wantsContextCheck(vk: engineKey.vk, nowMs: now),
               let around = target.contextAroundCaret(),
               let cmds = drv.contextCheck(before: around.before, textAfter: around.textAfter, nowMs: now) {
                runSession(cmds, target: target)
            }
            if engineKey.vk == Self.vkBackspace || keyEvent.isAssistHotkey() {
                // Hoàn tác bằng Backspace / phím tắt Trợ lý: session so đuôi văn bản thật (D12).
                sendSurrounding(drv, target: target, nowMs: now)
            }
            if let cmds = drv.key(down: true, vk: engineKey.vk, ch: engineKey.ch, mods: engineKey.mods, nowMs: now) {
                return runSession(cmds, target: target) ?? false
            }
        }
        if !marked.text.isEmpty {
            commitBeforeHide(sender)
        }
        return false
    }

    // ------------------------------------------------------------- commit B13

    /// Chord hệ thống: chốt marked (nếu có) thành text thật rồi quên từ đang gõ.
    /// Reset engine của transcode + session: nhánh riêng adapter đã chốt/bỏ chữ đang soạn trên client,
    /// session phải quên từ đó — lệnh của lượt reset bị bỏ (chữ đã ở trên client, không chốt lặp).
    /// `focusIn`: con trỏ vừa vào ô. E233: ngay sau Enter (ô chat gửi tin xong bỏ rồi trả con trỏ) thì session vẫn coi
    /// là đầu dòng; lúc khác thì xoá sạch như mọi reset.
    func resetEngine(focusIn: Bool = false) {
        engine?.reset()
        if let drv = sessionDriver, drv.isActive {
            let now = Self.nowMs(ProcessInfo.processInfo.systemUptime)
            if focusIn {
                _ = drv.reset(kind: UInt32(IME_SRESET_TOOLKIT), nowMs: now)
            } else {
                drv.resetApp(nowMs: now)
            }
        }
    }

    /// SF-16c: thực thi một lô lệnh session — văn bản qua `SessionExecutor`, phần còn lại bằng UI/timer native.
    /// Trả quyết định phím (nil = lô không có). G8: không log chữ.
    @discardableResult
    func runSession(_ cmds: [SessionCmd], target: TextTarget) -> Bool? {
        let r = sessionExec.apply(cmds, to: target)
        for cmd in r.sideEffects {
            switch cmd.kind {
            case UInt32(IME_SCMD_GHOST):
                if cmd.text.isEmpty {
                    hidePredictionPreview()
                } else if sessionAssist.isEmpty {
                    predictionPreview = cmd.text
                    candidatePanel?.update()
                    candidatePanel?.show()
                }
            case UInt32(IME_SCMD_ASSIST_SHOW):
                sessionAssist = Self.sessionAssistLabels(cmd.text)
                if sessionAssist.isEmpty {
                    hideSessionAssist()
                } else {
                    predictionPreview = nil
                    candidatePanel?.update()
                    candidatePanel?.show()
                }
            case UInt32(IME_SCMD_ASSIST_HIDE):
                hideSessionAssist()
            case UInt32(IME_SCMD_EMOJI_INLINE_SHOW):
                sessionEmojiInline = Self.emojiInlineLabels(cmd.text)
                sessionEmojiSelected = Int(cmd.arg0)
                if sessionEmojiInline.isEmpty {
                    hideSessionEmojiInline()
                } else {
                    predictionPreview = nil
                    sessionAssist.removeAll()
                    if let panel = candidatePanel {
                        panel.update()
                        panel.show()
                        let cid = panel.candidateIdentifier(atLineNumber: sessionEmojiSelected)
                        if cid != NSNotFound {
                            panel.selectCandidate(withIdentifier: cid)
                        }
                    }
                }
            case UInt32(IME_SCMD_EMOJI_INLINE_HIDE):
                hideSessionEmojiInline()
            case UInt32(IME_SCMD_EMOJI_OPEN_BROWSER):
                // EMOJI-6f: dòng "Mở bảng emoji đầy đủ" — nhờ TextVN.app (tiến trình khác) mở cửa sổ Bảng Emoji.
                Self.requestOpenEmojiBrowser()
            case UInt32(IME_SCMD_MATH_SMART_PASTE):
                // MATH-4 (G8/G22): kiểm tra pasteboard concealed/transient, gọi session chuyển đổi và chèn.
                performMathSmartPaste(target: target)
            case UInt32(IME_SCMD_TIMER_START):
                startSessionTimer(id: cmd.arg0, ms: cmd.arg1)
            case UInt32(IME_SCMD_TIMER_CANCEL):
                sessionTimers.removeValue(forKey: cmd.arg0)?.invalidate()
            case UInt32(IME_SCMD_IPC):
                // SF-19: session phát message IPC (vd. `AssistReport` — toast "Đã sửa N lỗi"); adapter là transport.
                if let msg = IpcMessage.decode(Data(cmd.text.utf8)) {
                    ipc.send(msg)
                }
            default:
                // Chỉ báo chế độ: chế độ Việt/Anh của macOS vẫn do adapter giữ (phím chuyển đi `flagsChanged`);
                // GHOST_AFTER_KEYUP: IMK không có key-up.
                break
            }
        }
        return r.eaten
    }

    /// `IME_SCMD_ASSIST_SHOW`: mỗi dòng "nhãn<TAB>thay thế" ⇒ nhãn hiển thị (thứ tự = chỉ số chọn).
    static func sessionAssistLabels(_ text: String) -> [String] {
        guard !text.isEmpty else { return [] }
        return text.split(separator: "\n", omittingEmptySubsequences: false).map { line in
            String(line.split(separator: "\t", maxSplits: 1, omittingEmptySubsequences: false).first ?? "")
        }
    }

    private func hideSessionAssist() {
        sessionAssist.removeAll()
        if predictionPreview == nil && sessionEmojiInline.isEmpty { candidatePanel?.hide() }
    }

    /// `IME_SCMD_EMOJI_INLINE_SHOW`: mỗi mục "glyph<US>shortcode" (cách nhau '<RS>') ⇒ nhãn "glyph shortcode".
    static func emojiInlineLabels(_ text: String) -> [String] {
        guard !text.isEmpty else { return [] }
        return text.split(separator: "\u{1E}", omittingEmptySubsequences: true).map { item in
            let parts = item.split(separator: "\u{1F}", maxSplits: 1, omittingEmptySubsequences: false)
            if parts.count == 2 {
                // EMOJI-6f: shortcode RỖNG = dòng cuối "Mở bảng emoji đầy đủ" (nhãn chung từ danh mục chữ).
                if parts[1].isEmpty { return "\(parts[0])  \(UiStrings.emojiInlineMore)" }
                return "\(parts[0]) \(parts[1])"
            }
            return String(item)
        }
    }

    /// EMOJI-6f: tên thông báo liên tiến trình mà TextVN.app lắng nghe để mở Bảng Emoji đầy đủ (gate
    /// `config/tests/emoji_6f_open_full.rs` khoá hai bên cùng một chuỗi).
    static let openEmojiBrowserNotification = "vn.textvn.openEmojiBrowser"

    static func requestOpenEmojiBrowser() {
        DistributedNotificationCenter.default().postNotificationName(
            Notification.Name(openEmojiBrowserNotification),
            object: nil,
            userInfo: nil,
            deliverImmediately: true
        )
    }

    private func hideSessionEmojiInline() {
        sessionEmojiInline.removeAll()
        sessionEmojiSelected = 0
        if predictionPreview == nil && sessionAssist.isEmpty { candidatePanel?.hide() }
    }

    private func startSessionTimer(id: UInt32, ms: UInt32) {
        sessionTimers.removeValue(forKey: id)?.invalidate()
        sessionTimers[id] = Timer.scheduledTimer(withTimeInterval: TimeInterval(ms) / 1000, repeats: false) {
            [weak self] _ in self?.sessionTimerFired(id)
        }
    }

    /// Timer session nhảy: báo chữ trước caret (D12 của tự sửa / kiểm câu) rồi `IME_SEV_TIMER`.
    private func sessionTimerFired(_ id: UInt32) {
        sessionTimers[id] = nil
        guard let drv = sessionDriver, drv.isActive, let target = clientTarget(client()) else { return }
        let now = Self.nowMs(ProcessInfo.processInfo.systemUptime)
        syncSessionAssist(drv, target: target, nowMs: now)
        sendSurrounding(drv, target: target, nowMs: now)
        if let cmds = drv.timer(id: id, nowMs: now) {
            runSession(cmds, target: target)
        }
        // LOOP-1: việc tốn kém (kiểm câu lúc dừng gõ) chạy ở lượt runloop kế — phím đang chờ được xử lý trước.
        DispatchQueue.main.async { [weak self] in self?.pollSessionIdle() }
    }

    /// LOOP-1 (P0-8 §7): chạy việc đường chậm của session trong ngân sách; còn việc ⇒ hẹn lượt kế.
    func pollSessionIdle() {
        guard let drv = sessionDriver, drv.isActive, let target = clientTarget(client()),
              let r = drv.pollIdle(budgetUs: Self.idleBudgetUs,
                                   nowMs: Self.nowMs(ProcessInfo.processInfo.systemUptime)) else { return }
        runSession(r.cmds, target: target)
        if r.pending {
            DispatchQueue.main.async { [weak self] in self?.pollSessionIdle() }
        }
    }

    /// Ngân sách một lượt đường chậm (= chi phí khai báo của một lần kiểm câu, `ASSIST_CHECK_COST_US`).
    static let idleBudgetUs: UInt32 = 10_000

    /// SF-16c: driver mới (init / test gán) — đường chậm LOOP-1, bộ kiểm chính tả của OS, báo lại kill-switch.
    private func configureSessionDriver() {
        sessionAssistOn = nil
        guard let drv = sessionDriver, drv.isActive else { return }
        drv.setIdlePoll(true)
        MacSpellProvider.shared.attach(to: drv)
    }

    private func sendSurrounding(_ drv: SessionDriver, target: TextTarget, nowMs: UInt64) {
        guard let before = target.textBeforeCaret() else { return }
        if let cmds = drv.surrounding(String(before.suffix(256)), nowMs: nowMs) {
            runSession(cmds, target: target)
        }
    }

    /// Kill-switch Trợ lý (khay/menu, `ViStateStore`) ⇒ session qua IPC `StateUpdate{"assist"}` — CÙNG khoá
    /// Windows/Linux (D20); chỉ gửi khi đổi.
    private func syncSessionAssist(_ drv: SessionDriver, target: TextTarget, nowMs: UInt64) {
        let on = assistKillSwitchOn
        guard sessionAssistOn != on else { return }
        sessionAssistOn = on
        let msg = IpcMessage.stateUpdate(appID: IpcMessage.assistAppID, enabled: on, version: 0)
        if let cmds = drv.ipc(msg.jsonData, nowMs: nowMs) {
            runSession(cmds, target: target)
        }
    }

    /// Test: chạy ngay các timer session đang hẹn theo thứ tự hạn (timer hẹn thêm trong lúc chạy cũng được chạy,
    /// tối đa 8 lượt) — thay vì chờ runloop.
    func fireSessionTimersForTest() {
        for _ in 0 ..< 8 {
            guard let next = sessionTimers.min(by: { $0.value.fireDate < $1.value.fireDate }) else { return }
            next.value.invalidate()
            sessionTimerFired(next.key)
            pollSessionIdle()
        }
    }

    /// SF-23a-3: session là đường gõ DUY NHẤT (mã cũ đã xoá) — luôn bật.
    static var sessionDriveEnabled: Bool { true }

    private func finishWordBeforeChord(_ sender: Any!) {
        commitBeforeHide(sender)
        resetEngine()
    }

    private func commitBeforeHide(_ sender: Any!) {
        guard !marked.text.isEmpty, let target = clientTarget(sender) else {
            marked.clear()
            resetEngine()
            return
        }
        // Vòng 43 (Pass D3 follow-up): guard F9 — app
        // đã TỰ commit marked (NSTextView hay làm khi mất focus/click) thì
        // markedRange == NSNotFound; chèn thêm marked.text là NHÂN ĐÔI từ.
        if target.markedRange().location == NSNotFound {
            marked.clear()
            resetEngine()
            return
        }
        // B13: chữ đang marked trở thành text vĩnh viễn — không mất chữ.
        target.insert(marked.text, replacementRange: .notFound)
        marked.clear()
        resetEngine()
    }

    /// OP-007 (R2-139): đọc vùng chọn → engine chuyển mã → thay thế bằng IMK
    /// `insertText` với replacement range = vùng chọn. `true` = đã chạy đường
    /// convert tới khi đọc được selection (kể cả khi engine quyết không đổi —
    /// khớp Windows "RequestEditSession OK ⇒ nuốt"); `false` = không selection /
    /// không engine ⇒ phím tới app. Document đã đổi ⇒ reset engine + huỷ undo
    /// trợ lý (Windows: `reset_engine` + `clear_assist_undo`). Không log text (S2).
    private func performSelectionConvert(_ sender: Any!) -> Bool {
        // S3 (review 1 + A3): ô mật khẩu — selection trong ô password chính là
        // mật khẩu. Chặn 3 lớp: (1) secure event input toàn cục (S8); (2) field
        // bị đánh dấu secure bởi field-detect; (3) field CHƯA xếp loại xong
        // (role == .unknown — AX-gather async 0,3s; fallback `secure:false` của
        // gatherContext không được tin trong cửa sổ đầu sau focus).
        if secureMode {
            return false
        }
        let pid = Self.clientPid(sender)
        guard let ctx = fieldDetect.cached(for: pid),
              ctx.role != FieldRole.unknown, !ctx.secure else {
            return false
        }
        guard let engine, let target = clientTarget(sender) else { return false }
        // A4: đọc range TRƯỚC rồi đọc text THEO ĐÚNG range đó — 1 nguồn, chống
        // TOCTOU giữa 2 lời gọi IMK rời (selectedText + selectionRange).
        let range = target.selectionRange()
        guard range.location != NSNotFound, range.length > 0, range.length <= 64_000
        else { return false }
        guard let selected = target.text(in: range) else { return false }
        guard let converted = engine.convertSelection(selected) else { return true }
        target.insert(converted, replacementRange: range)
        resetEngine()
        Diagnostics.log("transcode selection applied")
        return true
    }

    /// SEL-2b: đọc vùng chọn → SEL-1 (`ImeEngine.fixSelection`, chỉ mục an toàn) → thay bằng MỘT
    /// `insertText(replacementRange:)` ⇒ một bước ⌘Z của app. `true` = đã đọc được vùng chọn (kể cả khi
    /// văn bản sạch — như Windows/Linux nuốt F7); `false` = không chạy ⇒ phím tới app. Không log text (S2).
    private func performSelectionCheck(_ sender: Any!) -> Bool {
        // S3: cùng 3 lớp chặn ô mật khẩu như `performSelectionConvert`.
        if secureMode {
            return false
        }
        let pid = Self.clientPid(sender)
        guard let ctx = fieldDetect.cached(for: pid),
              ctx.role != FieldRole.unknown, !ctx.secure else {
            return false
        }
        guard isAssistActive(for: ctx.appID, explicit: true) else { return false }
        guard let engine, let target = clientTarget(sender) else { return false }
        let range = target.selectionRange()
        // Trần SEL-1: 200 000 ký tự (độ dài UTF-16 ≥ số ký tự nên chặn trên an toàn ×2 cho cặp surrogate).
        guard range.location != NSNotFound, range.length > 0,
              range.length <= Int(IME_DOCUMENT_MAX_CHARS) * 2
        else { return false }
        guard let selected = target.text(in: range) else { return false }
        guard let fixed = engine.fixSelection(
            selected, autoCapitalize: assistSettings.auto_capitalize) else { return true }
        target.insert(fixed.text, replacementRange: range)
        resetEngine()
        sessionDriver?.noteSelFixes(fixed.fixes)
        Diagnostics.log("selection check applied")
        return true
    }

    // ------------------------------------------------------------- strategy

    /// Strategy qua FFI dùng chung (`StrategyResolver` — Swift KHÔNG viết lại thuật
    /// toán, P2-3 §5) → cơ chế áp text. Lỗi FFI (`-1`) → BackspaceType (an toàn
    /// nhất); non-preedit hạ Preedit → BackspaceType. Tách static để test.
    static func outputStrategy(hint: Int64, nonPreedit: Bool) -> OutputStrategy {
        effectiveStrategy(OutputStrategy(raw: hint) ?? .backspaceType, nonPreedit: nonPreedit)
    }

    /// Gather field context: cache-first (MAC-031). Cache miss → role unknown,
    /// AX gather async sẽ `store()` cho lần sau — handle() không bao giờ query AX.
    private func gatherContext(from sender: Any!, force: Bool) -> FieldContext {
        if let testAppID {
            return FieldContext(appID: testAppID, role: FieldRole.unknown, secure: false)
        }
        let pid = Self.clientPid(sender)
        if !force, let cached = fieldDetect.cached(for: pid) {
            return cached
        }
        let fallback = FieldContext(
            appID: Self.appID(for: pid), role: FieldRole.unknown, secure: false
        )
        fieldDetect.store(fallback, for: pid)
        // Gather async: AX query trên queue riêng, kết quả qua store() (P2-3 §2).
        Self.gatherAX(for: pid, fieldDetect: fieldDetect)
        return fallback
    }

    // ------------------------------------------------------------- IPC delegate

    public func ipcClient(_ client: IpcClient, didReceive message: IpcMessage) {
        // B12: IpcClient marshal delegate về main (F16) — ràng buộc bằng
        // precondition để regression (marshal bị gỡ) sập ngay ở debug thay vì
        // data race âm thầm trên state main-thread.
        assert(Thread.isMainThread, "ipcClient must be called on main thread")
        switch message {
        case let .configReload(version):
            // Vòng 43 (Pass D2 F3): core `set_options` CLEAR từ đang gở —
            // Windows/IBus/Fcitx5 chỉ sync config khi KHÔNG có composition
            // (IBus/Fcitx5 comp rỗng; Windows `sync_config` chạy cùng điều
            // kiện ở đường phím) ⇒ macOS defer khi marked đang mở.
            if !marked.isEmpty {
                Diagnostics.log("ipc ConfigReload v\(version) — defer tới ranh giới từ")
                pendingConfigReload = true
                return
            }
            applyConfigReload(version: version)
        case let .stateUpdate(appID, enabled, _):
            // Toàn cục = `IpcMessage.globalAppID` ("*") — MỘT quy ước (R3 F3-1);
            // app khác → override per-app (menu bar "Bật tiếng Việt cho <app>").
            if appID == IpcMessage.assistAppID {
                // Kill-switch Trợ lý ngữ pháp (D20) — KHÔNG phải app override.
                ViStateStore.shared.applyAssistState(enabled)
                Diagnostics.log("ipc assist kill-switch \(enabled ? "on" : "off")")
                return
            }
            viState.apply(stateUpdate: appID, enabled: enabled)
        case let .snapshot(_, state, appdbVersion, _):
            // Server gửi Snapshot sau `GetSnapshot` — áp cả "*" lẫn per-app;
            // trước đây bỏ qua hoàn toàn nên state ban đầu không bao giờ được áp.
            Diagnostics.log("ipc snapshot received (\(state.count) entries, appdb \(appdbVersion))")
            ipcOnline = true
            // `applySnapshot` áp cả khoá kill-switch `state["assist"]` (D20).
            if ViStateStore.shared.applySnapshot(state) {
                // R2-44: toggle lúc offline thắng "*" cũ của server — báo TextVN.app
                // để app ghi `config.enabled` và broadcast cho mọi controller.
                ipc.send(.toggleViEn(appID: IpcMessage.globalAppID, enabled: viState.globalEnabled))
            }
            Diagnostics.log("ipc assist kill-switch \(assistKillSwitchOn ? "on" : "off")")
        default:
            break
        }
    }

    public func ipcClientDidDisconnect(_ client: IpcClient) {
        // Offline: giữ config/state đã đọc — gõ vẫn chạy (P0-3 §4).
        ipcOnline = false
        Diagnostics.log("ipc offline — engine keeps last config")
    }

    /// Vòng 43 (Pass D2 F3): ConfigReload đến qua IPC KHÔNG có client — khi
    /// đang có marked thì hoãn sang `pendingConfigReload`, áp ở phím kế có
    /// marked rỗng (đầu `handle`).
    private var pendingConfigReload = false

    private func applyConfigReload(version: UInt64) {
        Diagnostics.log("ipc ConfigReload v\(version)")
        if let cfg = Self.loadConfig() {
            applyConfig(cfg)
        }
    }

    /// Áp một config.json đã đọc (ConfigReload; test SF-10 đưa thẳng từ bộ nhớ, không đụng tệp thật).
    func applyConfig(_ cfg: Data) {
        _ = engine?.reloadConfig(Self.engineConfig(cfg))
        sessionDriver?.reloadConfig(Self.engineConfig(cfg))
        nonPreedit = Self.configNonPreedit(in: cfg)
        assistSettings = Self.configAssist(in: cfg)
        // `config.enabled` là nguồn sự thật của toggle toàn cục (macOS
        // không có state.json) — giữ viState đồng bộ khi đổi từ Settings.
        if let enabled = Self.configEnabled(in: cfg) {
            viState.apply(stateUpdate: IpcMessage.globalAppID, enabled: enabled)
        }
    }

    // ------------------------------------------------------------- helpers

    /// Huỷ lần nhấn Ctrl/Shift đang chờ (mất focus, commit, đóng client).
    private func resetModifierTap() {
        modTap.reset()
    }

    /// Đồng hồ ms đơn điệu cho session (IMK không có đồng hồ riêng).
    static func nowMs(_ uptime: TimeInterval) -> UInt64 {
        UInt64(max(0, uptime) * 1000)
    }

    private func toggleVietnamese(_ sender: Any!) -> Bool {
        // Vòng 43 (Pass D2 F1): chốt marked + reset engine TRƯỚC khi đổi state —
        // parity Windows (`toggle_vietnamese` end_composition + reset_engine) và
        // IBus/Fcitx5 (`finish_word`). Thiếu bước này, phím kế đi đường .pass với
        // marked còn mở ⇒ NSTextInputClient thay thế marked range ⇒ MẤT từ đang gõ.
        commitBeforeHide(sender)
        // Offline (TextVN.app không chạy): trạng thái giữ trong ViStateStore và được
        // gửi lại ở Snapshot kế tiếp (R2-44) — send() dưới đây bị bỏ khi offline.
        let newValue = ViStateStore.shared.toggleGlobal(online: ipcOnline)
        Diagnostics.log("toggle vi=\(newValue)")
        // Client gửi ToggleViEn (client→server — review R1 F15); server broadcast
        // StateUpdate lại cho mọi client. Gửi .stateUpdate là sai chiều → disconnect.
        ipc.send(.toggleViEn(appID: IpcMessage.globalAppID, enabled: newValue))
        return true // nuốt Space toggle
    }

    /// VK canonical (Win) của Enter/Tab — `keymap::vk` trong core.
    static let vkReturn: UInt32 = 0x0D
    static let vkTab: UInt32 = 0x09
    static let vkBackspace: UInt32 = 0x08
    static let vkBack: UInt32 = 0x08

    /// Ctrl+Shift+Space — so MASK, bỏ bit Caps/Fn (ADR-011: CapsLock là kiểu gõ
    /// hoa, không được làm chết hotkey). Tách static để test không cần IMKServer.
    static func isToggleChord(mods: UInt32, keyCode: UInt16) -> Bool {
        let ignore = FFI.modCaps | FFI.modFn
        return keyCode == kVK_Space
            && (mods & ~ignore) == (FFI.modCtrl | FFI.modShift)
    }

    /// P12: `Ctrl+Option+E` (`kVK_ANSI_E` = 14) mở Bảng Emoji nhẹ.
    static func isEmojiPickerChord(mods: UInt32, keyCode: UInt16) -> Bool {
        let ignore = FFI.modCaps | FFI.modFn
        return keyCode == UInt16(kVK_ANSI_E)
            && (mods & ~ignore) == (FFI.modCtrl | FFI.modAlt)
    }

    /// OP-007 (P5 §7.4) · R2-139: chord `Ctrl+Shift+F9` chuyển mã vùng bôi
    /// đen — so MASK bỏ Caps/Fn như `isToggleChord` (parity khớp `win-tsf
    /// assist::is_transcode_chord`: Ctrl+Shift, không Alt/Win; Ctrl+F9 /
    /// Shift+F9 là Recall phải không dính). Tách static để test.
    static func isTranscodeChord(mods: UInt32, keyCode: UInt16) -> Bool {
        let ignore = FFI.modCaps | FFI.modFn
        return keyCode == kVK_F9
            && (mods & ~ignore) == (FFI.modCtrl | FFI.modShift)
    }


    /// SEL-2b: chord `Ctrl+Shift+F7` kiểm tra & sửa vùng bôi đen — parity `win-tsf
    /// assist::is_selection_check_chord` và Linux `lc_is_selection_check_hotkey`: Ctrl+Shift, không
    /// Alt/Cmd; bỏ bit Caps/Fn (ADR-011). Tách static để test.
    static func isSelectionCheckChord(mods: UInt32, keyCode: UInt16) -> Bool {
        let ignore = FFI.modCaps | FFI.modFn
        return keyCode == kVK_F7
            && (mods & ~ignore) == (FFI.modCtrl | FFI.modShift)
    }

    /// Kiểm tra modifier tap: Ctrl+Shift được bấm cùng lúc rồi nhả ra mà không kèm phím khác (như Windows/Linux).
    static func isCtrlShiftTap(
        wasCtrl: Bool,
        wasShift: Bool,
        currentCtrl: Bool,
        currentShift: Bool,
        otherKeyPressed: Bool
    ) -> Bool {
        wasCtrl && wasShift && (!currentCtrl || !currentShift) && !otherKeyPressed
    }

    /// Giữ Ctrl lâu hơn ngần này không còn là "tap": người dùng đang Ctrl+click, Ctrl+lăn
    /// chuột… mà bộ gõ không thấy (R2-143 — cùng trị số Windows/Linux).
    static let ctrlTapMaxSeconds: TimeInterval = 0.4

    /// Kiểm tra standalone Ctrl tap: Ctrl bấm rồi nhả đơn lẻ (không kèm Shift/Alt/Cmd hay phím khác).
    static func isCtrlTap(
        wasCtrl: Bool,
        wasShift: Bool,
        currentCtrl: Bool,
        currentShift: Bool,
        hasAltOrCmd: Bool,
        otherKeyPressed: Bool,
        heldSeconds: TimeInterval = 0
    ) -> Bool {
        wasCtrl && !wasShift && !currentCtrl && !currentShift && !hasAltOrCmd && !otherKeyPressed
            && heldSeconds <= ctrlTapMaxSeconds
    }

    /// App terminal theo bundle ID (so không phân biệt hoa thường, G22: gọi 1 nguồn Rust qua FFI).
    static func isTerminalApp(_ bundleID: String) -> Bool {
        FieldDetectCore.isTerminalApp(bundleID)
    }

    /// Hint gửi engine. Tiếng Việt tắt thì resolver luôn trả Passthrough, nhưng engine hiểu
    /// hint đó là "app cấm tuyệt đối" và tắt luôn dự đoán tiếng Anh của Mode EN — chỉ giữ
    /// Passthrough khi chính app/ô nhập yêu cầu (`appLevel`, resolve với tiếng Việt bật);
    /// còn lại trả -1 (tự chọn) như TSF và Linux (R2-143).
    static func engineHint(viEnabled: Bool, resolved: Int64, appLevel: Int64) -> Int64 {
        if !viEnabled && appLevel != OutputStrategy.passthrough.rawValue {
            return -1
        }
        return resolved
    }

    private func handleCtrlTap(_ sender: Any!) {
        // Ctrl tap là luật của session (E103 ≤ 400 ms, chốt/khôi phục từ) — cặp down/up của Ctrl.
        guard let drv = sessionDriver, drv.isActive, let target = clientTarget(sender) else { return }
        // Self-heal: app đã tự commit marked ⇒ session quên từ (resetEngine), không áp lệnh cũ.
        if marked.text.isEmpty == false, target.markedRange().location == NSNotFound {
            Diagnostics.log("self-heal: marked desync — reset")
            marked.clear()
            resetEngine()
            return
        }
        let now = Self.nowMs(ProcessInfo.processInfo.systemUptime)
        let vkCtrl: UInt32 = 0x11 // VK_CONTROL
        // IMK: Ctrl xuống `mods = 0` ⇒ session chỉ ghi nhận (forward); key-up đưa cặp Ctrl cho engine.
        if let down = drv.key(down: true, vk: vkCtrl, ch: 0, mods: 0, nowMs: now) {
            runSession(down, target: target)
        }
        if let up = drv.key(down: false, vk: vkCtrl, ch: 0, mods: 0, nowMs: now) {
            runSession(up, target: target)
        }
    }

private func clientTarget(_ sender: Any!) -> TextTarget? {
        let base: TextTarget
        if let testTarget {
            base = testTarget
        } else {
            // Client của IMK conform `IMKTextInput` (documented Apple contract).
            guard let sender, let client = sender as? IMKTextInput else {
                return nil
            }
            base = IMKTextTarget(client: client)
        }
        return base
    }

    /// PID của app đang focus (frontmost) — app_id cho preset (P2-3 §1).
    /// B9: ưu tiên danh tính client từ `sender` (bundle id → NSRunningApplication)
    /// vì `NSWorkspace.frontmostApplication` có thể trỏ panel phụ/XPC khi focus
    /// nằm ở cửa sổ không phải frontmost app → preset sai. Không lấy được từ
    /// sender thì rơi về frontmost (hành vi cũ, đúng trong đa số ca).
    static func clientPid(_ sender: Any? = nil) -> pid_t {
        if let pid = pidFromSender(sender) {
            return pid
        }
        return NSWorkspace.shared.frontmostApplication?.processIdentifier ?? 0
    }

    /// Trích pid từ `sender` (IMKTextInput/NSString bundle id). Trả nil nếu
    /// không xác định được — caller rơi về frontmost.
    private static func pidFromSender(_ sender: Any?) -> pid_t? {
        guard let sender else { return nil }
        var bundleID: String?
        if let client = sender as? IMKTextInput {
            // bundleIdentifier() trả String? — chỉ nhận khi không nil và không rỗng.
            let bid = client.bundleIdentifier()
            if let bid, !bid.isEmpty {
                bundleID = bid
            }
        } else if let s = sender as? String, !s.isEmpty {
            bundleID = s
        }
        guard let bundleID else { return nil }
        let apps = NSRunningApplication.runningApplications(withBundleIdentifier: bundleID)
        return apps.first(where: { $0.isActive })?.processIdentifier ?? apps.first?.processIdentifier
    }

    static func appID(for pid: pid_t) -> String {
        guard pid != 0,
              let app = NSRunningApplication(processIdentifier: pid) else {
            return "unknown"
        }
        return FieldDetect.normalizeAppID(
            bundleID: app.bundleIdentifier,
            executableName: app.executableURL?.lastPathComponent
        )
    }

    static var configURL: URL {
        FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent("Library/Application Support/TextVN/config.json")
    }

    static func loadConfig() -> Data? {
        try? Data(contentsOf: configURL)
    }

    /// R2-152: lưu dữ liệu học vào config.json (macOS không có đường tray như Windows).
    /// SF-23a-3: engine học là engine trong session — lưu nó qua `stylePersist`.
    private func persistStyleProfile() {
        if let drv = sessionDriver, drv.isActive, !drv.stylePersist(path: Self.configURL.path) {
            Diagnostics.log("session style persist failed")
        }
    }

    /// Đọc `enabled` từ config.json (thiếu khoá → nil = giữ mặc định hiện tại).
    static func configEnabled(in data: Data?) -> Bool? {
        guard let data,
              let obj = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any]
        else { return nil }
        return obj["enabled"] as? Bool
    }

    /// Vòng 15 (BUG-05): tôn trọng toggle "Gõ không gạch chân" — Preedit
    /// (gạch chân composition) → BackspaceType (delete+type, không gạch chân).
    /// Tách static để swift test gọi trực tiếp (không cần IMKServer).
    static func effectiveStrategy(
        _ strategy: OutputStrategy, nonPreedit: Bool
    ) -> OutputStrategy {
        (nonPreedit && strategy == .preedit) ? .backspaceType : strategy
    }

    /// Thiếu khoá / config hỏng → `false` (gạch chân) — CÙNG mặc định khi decode
    /// của `ConfigModel` (TextVN.app) và CHANGELOG 0.2.27. Bản cài mới ghi khoá tường minh.
    /// Đọc cấu hình ssist từ config.json.
    static func configAssist(in data: Data?) -> AssistSettings {
        AssistConfigParser.parse(from: data)
    }

    static func configNonPreedit(in data: Data?) -> Bool {
        guard let data,
              let obj = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any]
        else { return false }
        return obj["non_preedit"] as? Bool ?? false
    }

    /// R2-44: config cho engine với `enabled = true`. `config.enabled` chỉ là trạng
    /// thái toàn cục BAN ĐẦU (ViState); engine gate `opts.enabled && ctx.enabled`
    /// nên để nguyên `false` thì Ctrl+Shift chỉ đổi ctx và không bật lại được khi
    /// TextVN.app không chạy (không ai gửi ConfigReload). JSON không parse được →
    /// trả nguyên bản (engine tự từ chối như trước).
    static func engineConfig(_ data: Data) -> Data {
        guard var obj = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any]
        else { return data }
        obj["enabled"] = true
        return (try? JSONSerialization.data(withJSONObject: obj)) ?? data
    }

    /// Gather AX bất đồng bộ (không block handle). V1: role từ focused element
    /// nếu query được; MAC-030/031 nâng cấp qua AXObserver + cache chi tiết hơn.
    static func gatherAX(for pid: pid_t, fieldDetect: FieldDetect) {
        // B7: chặn gather chồng cho cùng pid (cache miss liên tiếp) — tránh kết
        // quả cũ ghi đè context mới.
        guard fieldDetect.beginGather(pid: pid) else { return }
        DispatchQueue.global(qos: .utility).async {
            defer { fieldDetect.endGather(pid: pid) }
            var ctx = FieldContext(appID: appID(for: pid), role: FieldRole.unknown, secure: false)
            if pid != 0 {
                let app = AXUIElementCreateApplication(pid)
                // B7: giới hạn messaging timeout — mặc định AX có thể chờ tới ~6s
                // cho app không phản hồi (treo gather). 0.3s đủ cho app khoẻ.
                AXUIElementSetMessagingTimeout(app, 0.3)
                var value: CFTypeRef?
                let rc = AXUIElementCopyAttributeValue(
                    app, kAXFocusedUIElementAttribute as CFString, &value
                )
                // SAFETY: `unsafeDowncast` chỉ chạy sau khi kiểm CFTypeID khớp
                // AXUIElementGetTypeID() — app trả kiểu khác (String/Array…) thì bỏ
                // qua, không trap (fail-open S4).
                if rc == .success, let element = value,
                   CFGetTypeID(element) == AXUIElementGetTypeID() {
                    let ax = unsafeDowncast(element as AnyObject, to: AXUIElement.self)
                    let snapshot = Self.axSnapshot(of: ax)
                    let (role, secure) = FieldRules.map(snapshot)
                    ctx = FieldContext(appID: ctx.appID, role: role, secure: secure)
                }
            }
            fieldDetect.store(ctx, for: pid)
        }
    }

    static func axSnapshot(of element: AXUIElement) -> AXSnapshot {
        func attr(_ name: String) -> String? {
            var value: CFTypeRef?
            let rc = AXUIElementCopyAttributeValue(element, name as CFString, &value)
            guard rc == .success else { return nil }
            return value as? String
        }
        return AXSnapshot(
            role: attr(kAXRoleAttribute),
            subrole: attr(kAXSubroleAttribute),
            placeholder: attr(kAXPlaceholderValueAttribute),
            description: attr(kAXDescriptionAttribute),
            title: attr(kAXTitleAttribute),
            identifier: attr(kAXIdentifierAttribute),
            // Secure Input mode hệ thống (Terminal sudo/ssh hỏi mật khẩu...):
            // trước đây hardcode `false` nên FieldRules không bao giờ thấy secure
            // khi app không lộ subrole AXSecureTextField (S8).
            secureInputMode: IsSecureEventInputEnabled()
        )
    }

    // ------------------------------------------------------------- assist (AS-060)

    /// Kill-switch Trợ lý ngữ pháp (D20) — server báo qua `state["assist"]`
    /// (Snapshot) hoặc `StateUpdate { app_id: "assist" }`. Tắt ⇒ adapter
    /// **không** kiểm tra nữa (kể cả khi `assist.mode` khác "off").
    /// Mặc định = BẬT (`ViStateStore.assistEnabled`).
    private var assistKillSwitchOn: Bool { ViStateStore.shared.assistEnabled }

    /// Quy tắc bật assist (thuần, test được không cần IMKServer):
    /// 1. kill-switch D20 phải BẬT;
    /// 2. `assist.mode` phải khác "off";
    /// 3. app không bị tắt riêng trong `per_app` (luật chung 3 OS — `AssistPolicy.appDisabled`, E108).
    static func assistAllowed(
        killSwitchOn: Bool,
        settings: AssistSettings,
        appID: String
    ) -> Bool {
        guard killSwitchOn else { return false }
        guard settings.isOn else { return false }
        return !AssistPolicy.appDisabled(perApp: settings.per_app, appID: appID)
    }

    /// `explicit` = phím tắt người dùng bấm (chạy cả ở Mode EN như Windows); kiểm tra tự động
    /// theo phím gõ chỉ khi tiếng Việt bật (R2-143).
    func isAssistActive(for appID: String, explicit: Bool = false) -> Bool {
        (explicit || viState.enabled(for: appID)) && Self.assistAllowed(
            killSwitchOn: assistKillSwitchOn,
            settings: assistSettings,
            appID: appID
        )
    }

    /// Phím nào hẹn lại timer idle (khớp `panel_idle::idle_arms` Windows và
    /// `lc_assist_idle_arms` Linux): chữ in được, dấu câu, xoá — khi tiếng Việt bật.
    /// SF-5: luật dùng chung 3 OS (`AssistPolicy` → `ime_assist_idle_arms`). Ký tự điều khiển C1
    /// (U+0080..U+009F) không còn tính là chữ — khớp Windows/Linux.
    static func assistIdleArms(ch: UInt32, vk: UInt32, viEnabled: Bool) -> Bool {
        AssistPolicy.idleArms(vk: vk, ch: ch, mods: 0, viEnabled: viEnabled)
    }

    /// R-3 / AS-050 (E105): luật MỘT nguồn `AssistPolicy.undoKey` (Cmd+Z, bỏ qua Caps Lock).
    static func isCmdZ(mods: UInt32, keyCode: UInt16) -> Bool {
        guard let vk = KeyMapMacGenerated.canonicalVK(UInt32(keyCode)) else { return false }
        return AssistPolicy.undoKey(vk: vk, mods: mods) == .undo
    }

    // ------------------------------------------------------------- IMK candidate panel

    /// Nhãn xem trước trong bảng ứng viên ("⇥ phần mềm") — cổng `GhostPolicy` do session quyết.
    static func previewLabel(_ ghost: String) -> String {
        GhostPolicy.label(ghost, gates: 0) ?? ""
    }

    private func hidePredictionPreview() {
        guard predictionPreview != nil else { return }
        predictionPreview = nil
        if sessionAssist.isEmpty && sessionEmojiInline.isEmpty { candidatePanel?.hide() }
    }

    public override func candidates(_ sender: Any!) -> [Any]! {
        if !sessionEmojiInline.isEmpty {
            return sessionEmojiInline as [Any]
        }
        if !sessionAssist.isEmpty {
            return sessionAssist as [Any]
        }
        if let ghost = predictionPreview {
            return [Self.previewLabel(ghost)] as [Any]
        }
        return []
    }

    public override func candidateSelected(_ candidateString: NSAttributedString!) {
        guard let str = candidateString?.string else { return }
        if let drv = sessionDriver, drv.isActive, let target = clientTarget(client()) {
            sessionCandidateSelected(str, drv: drv, target: target)
        }
    }

    /// SF-16c: chọn trong bảng khi session điều khiển — bản xem trước = Tab qua session (G19: cùng đường nhận
    /// dự đoán ⇒ Dream RSI đếm như gõ Tab); mục Trợ lý = `IME_SASSIST_SELECT` (session sửa + học).
    private func sessionCandidateSelected(_ str: String, drv: SessionDriver, target: TextTarget) {
        let now = Self.nowMs(ProcessInfo.processInfo.systemUptime)
        if !sessionEmojiInline.isEmpty, let idx = sessionEmojiInline.firstIndex(of: str) {
            sendSurrounding(drv, target: target, nowMs: now)
            if let cmds = drv.emojiAccept(index: UInt32(idx), nowMs: now) {
                runSession(cmds, target: target)
            }
            hideSessionEmojiInline()
            return
        }
        if sessionAssist.isEmpty, let ghost = predictionPreview, str == Self.previewLabel(ghost) {
            predictionPreview = nil
            if let cmds = drv.key(down: true, vk: Self.vkTab, ch: 0x09, mods: 0, nowMs: now) {
                runSession(cmds, target: target)
            }
            if predictionPreview == nil { candidatePanel?.hide() }
            return
        }
        if let idx = sessionAssist.firstIndex(of: str) {
            Diagnostics.log("assist: candidate selected (len=\(str.count))")
            sendSurrounding(drv, target: target, nowMs: now)
            if let cmds = drv.assistAction(UInt32(IME_SASSIST_SELECT), index: UInt32(idx), nowMs: now) {
                runSession(cmds, target: target)
            }
        }
        hideSessionAssist()
    }

    public override func candidateSelectionChanged(_ candidateString: NSAttributedString!) {
        // Callback tuỳ chọn khi di chuyển vệt chọn trong candidate panel
    }

    // MARK: - Testing hooks
    var currentAssistSettings: AssistSettings {
        get { assistSettings }
        set { assistSettings = newValue }
    }

    /// MATH-4 (G8): các định danh pasteboard đánh dấu nội dung nhạy cảm (1Password, KeePassXC, Bitwarden…).
    static let concealedPasteboardTypes: Set<String> = [
        "org.nspasteboard.ConcealedType",
        "org.nspasteboard.TransientType",
        "org.nspasteboard.AutoGeneratedType",
        "com.agilebits.onepassword",
    ]

    /// MATH-4 (G8): `true` nếu pasteboard có cờ riêng tư — TUYỆT ĐỐI không đọc hay chuyển đổi.
    static func pasteboardContainsConcealedType(_ typeNames: [String]) -> Bool {
        typeNames.contains { concealedPasteboardTypes.contains($0) }
    }

    /// MATH-4 (G8/G22): đọc clipboard macOS có kiểm bảo mật (chỉ đọc, không ghi đè pasteboard) →
    /// chuyển đổi qua `sessionDriver` → chèn trực tiếp kết quả tại caret.
    private func performMathSmartPaste(target: TextTarget) {
        guard let drv = sessionDriver, drv.isActive else { return }
        let pb = NSPasteboard.general
        let types = (pb.types ?? []).map(\.rawValue)
        if Self.pasteboardContainsConcealedType(types) {
            return
        }
        guard let clip = pb.string(forType: .string), !clip.isEmpty else { return }
        guard let result = drv.smartPaste(clip) else { return }
        target.insert(result.text, replacementRange: NSRange(location: NSNotFound, length: 0))
    }

    /// MATH-2: tổ hợp `Ctrl+Alt[+Shift]` (không Cmd) — dùng cho `Ctrl+Alt+M`/`Space`/`V` và lớp AltGr.
    static func isCtrlAltMathChord(_ keyEvent: KeyEvent) -> Bool {
        let m = keyEvent.mods & ~FFI.modCaps
        return m == (FFI.modCtrl | FFI.modAlt)
            || m == (FFI.modCtrl | FFI.modAlt | FFI.modShift)
    }

    /// MATH-2: tổ hợp phím Math cần đi qua `sessionDriver` (G22: session quyết định ăn hay fail-open):
    /// `Ctrl+Shift+M` (bật/tắt Math) và mọi `Ctrl+Alt[+Shift]` không Cmd (`Ctrl+Alt+M`, AltGr,
    /// phím tắt Math tuỳ chỉnh dạng `Ctrl+Alt+*`).
    static func isMathSessionChord(_ keyEvent: KeyEvent) -> Bool {
        let m = keyEvent.mods & ~FFI.modCaps
        if isCtrlAltMathChord(keyEvent) {
            return true
        }
        return keyEvent.vk == 0x4D && m == (FFI.modCtrl | FFI.modShift)
    }
}

/// Đếm chord thuần Swift (mirror `KeyEvent::is_chord` — P0-2 §1).
extension KeyEvent {
    func isChordSwift() -> Bool {
        if isAssistHotkey() { return false }
        return mods & (FFI.modCtrl | FFI.modAlt | FFI.modMeta) != 0
    }

    func isCtrlSpace() -> Bool {
        vk == 0x20 && (mods & ~FFI.modCaps) == FFI.modCtrl
    }

    /// R2-133: Option+Space — phím tắt trợ lý trên Mac (Ctrl+Space hệ thống giữ).
    func isAltSpace() -> Bool {
        vk == 0x20 && (mods & ~FFI.modCaps) == FFI.modAlt
    }

    /// Phím tắt trợ lý: Ctrl+Space hoặc Option+Space (parity Windows/Linux).
    func isAssistHotkey() -> Bool {
        isCtrlSpace() || isAltSpace()
    }

    /// Bản Ctrl+Space của phím này — engine dự đoán/duyệt vòng như nhau.
    func asCtrlSpace() -> KeyEvent {
        KeyEvent(vk: 0x20, ch: 0x20, mods: (mods & FFI.modCaps) | FFI.modCtrl,
                 keyDown: keyDown, isRepeat: isRepeat, isInjected: isInjected)
    }
}
