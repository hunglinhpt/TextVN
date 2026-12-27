// SPDX-License-Identifier: GPL-3.0-or-later
// AppDelegate.swift — macOS Menu Bar App & Status Item Controller (P2-4 §1, PLAN §3.6)

import Cocoa
import SwiftUI

public final class AppDelegate: NSObject, NSApplicationDelegate, IpcServerDelegate, NSMenuDelegate {
    public static let shared = AppDelegate()

    private var statusItem: NSStatusItem?
    private var settingsWindow: NSWindow?
    /// EMOJI-6e: cửa sổ "Bảng Emoji đầy đủ".
    private var emojiBrowserWindow: NSWindow?
    private let configStore = ConfigStore.shared
    private let ipcServer = IpcServer.shared
    private let autostartManager = AutostartManager.shared
    private var configWatcher: ConfigWatcher?
    private var workspaceObserver: NSObjectProtocol?
    /// App foreground gần nhất (không phải TextVN) — dùng cho mục per-app (F3-8).
    private var lastFrontAppID: String?
    private var lastFrontAppName: String = UiStrings.frontAppDefaultMac
    /// Số crash report IMK gửi qua IPC → badge `error` (P2-4 §1).
    private var crashCount: UInt32 = 0
    /// SEL-2: macOS Services provider cho menu chuột phải ▸ Services.
    private lazy var servicesProvider = TextVNServicesProvider(
        spellProvider: AppSpellProvider.shared,
        previewHandler: { edits in DocumentPreviewSheet.present(edits: edits) },
        // SEL-5b (G19a): lỗi sửa qua Services cộng vào Dream RSI `sel_fixes` của config.json.
        statsURL: TextVNConfig.defaultConfigURL()
    )

    private var isVietnameseMode: Bool = true {
        didSet {
            updateStatusIcon()
            updateMenuState()
        }
    }

    public override init() {
        super.init()
    }

    public func applicationDidFinishLaunching(_ notification: Notification) {
        let isSettings = CommandLine.arguments.contains("--settings")
        // F3-13: SMAppService KHÔNG truyền `--autostart` và trạng thái SM có thể
        // chỉ là `.requiresApproval` (bản chưa ký) ngay khi login item vẫn chạy →
        // không thể chỉ dựa `isAutostartEnabled()`. Thêm ý định trong config
        // (`autostart: true`) để login launch LUÔN yên lặng, không mở Cài đặt.
        let isLoginLaunch = CommandLine.arguments.contains("--autostart")
            || autostartManager.isAutostartConfigured()
            || configStore.config.autostart
        NSLog("[TextVN] launch: settings=%d loginLaunch=%d showDialogOnStartup=%d",
              isSettings ? 1 : 0, isLoginLaunch ? 1 : 0,
              configStore.config.show_dialog_on_startup ? 1 : 0)
        // 1. Single Instance Check (P2-4 §1)
        if isAnotherInstanceRunning() {
            // SMAppService does not forward --autostart. A duplicate login launch
            // must not open Settings in the instance already running.
            let isArgAutostart = CommandLine.arguments.contains("--autostart")
            if isSettings || !isArgAutostart {
                DistributedNotificationCenter.default().postNotificationName(
                    Notification.Name("vn.textvn.awake"),
                    object: nil,
                    userInfo: nil,
                    deliverImmediately: true
                )
            }
            NSApp.terminate(nil)
            return
        }

        DistributedNotificationCenter.default().addObserver(
            self,
            selector: #selector(handleAwakeNotification),
            name: Notification.Name("vn.textvn.awake"),
            object: nil
        )
        // EMOJI-6f: bộ gõ (IMK, tiến trình khác) yêu cầu mở Bảng Emoji đầy đủ từ dòng cuối của bảng gợi ý `:`.
        DistributedNotificationCenter.default().addObserver(
            self,
            selector: #selector(handleOpenEmojiBrowserNotification),
            name: Notification.Name("vn.textvn.openEmojiBrowser"),
            object: nil
        )

        // E169: khoá màn hình rồi mở lại ⇒ chọn lại TextVN nếu trước đó đang dùng.
        SessionInputRestorer.shared.start()

        // Nhớ app foreground gần nhất (bỏ chính TextVN) cho mục per-app (F3-8).
        refreshForegroundApp()
        workspaceObserver = NSWorkspace.shared.notificationCenter.addObserver(
            forName: NSWorkspace.didActivateApplicationNotification,
            object: nil,
            queue: .main
        ) { [weak self] note in
            guard let app = note.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication
            else { return }
            self?.rememberForegroundApp(app)
        }

        // config.json chưa có (cài bằng .pkg) → ghi mặc định đang hiển thị để IMK
        // đọc cùng giá trị, nhất là `non_preedit` (R2-49).
        configStore.persistIfMissing()

        // 2. Start IPC Server (P2-4 §2)
        ipcServer.delegate = self
        do {
            try ipcServer.start()
        } catch {
            NSLog("[TextVN] Failed to start IPC server: %@", error.localizedDescription)
        }

        // Hot-reload config.json sửa ngoài UI → broadcast tới IMK (MAC-053; review R3 F3-5).
        let watcher = ConfigWatcher(fileURL: TextVNConfig.defaultConfigURL()) { [weak self] in
            self?.handleConfigFileChanged()
        }
        watcher.start()
        configWatcher = watcher

        // 3. Initialize Status Item & Menu + NSServices (SEL-2)
        setupStatusItem()
        NSApp.servicesProvider = servicesProvider
        NSUpdateDynamicServices()

        // 4. Initial Launch Behavior
        if Self.shouldShowSettingsOnLaunch(
            arguments: CommandLine.arguments,
            autostartEnabled: isLoginLaunch,
            showDialogOnStartup: configStore.config.show_dialog_on_startup
        ) {
            showSettingsWindow()
        }
    }

    /// SMAppService launches the main app without custom arguments. When login
    /// startup is enabled, keep that path quiet; --settings remains explicit.
    public static func shouldShowSettingsOnLaunch(
        arguments: [String],
        autostartEnabled: Bool,
        showDialogOnStartup: Bool
    ) -> Bool {
        arguments.contains("--settings")
            || (showDialogOnStartup && !autostartEnabled && !arguments.contains("--autostart"))
    }

    public func applicationWillTerminate(_ notification: Notification) {
        if let workspaceObserver {
            NSWorkspace.shared.notificationCenter.removeObserver(workspaceObserver)
        }
        configWatcher?.stop()
        ipcServer.stop()
    }

    /// config.json đổi trên đĩa (đã debounce). File sai schema / chính app vừa ghi
    /// → `reloadFromDisk()` trả false, không broadcast.
    private func handleConfigFileChanged() {
        let wasEnabled = configStore.config.enabled
        guard configStore.reloadFromDisk() else { return }
        let ver = UInt64(Date().timeIntervalSince1970)
        if configStore.config.enabled != wasEnabled {
            isVietnameseMode = configStore.config.enabled // didSet dựng lại menu
            ipcServer.broadcastStateUpdate(appID: IpcServer.globalAppID, enabled: isVietnameseMode, version: ver)
        } else {
            rebuildMenu()
        }
        ipcServer.broadcastConfigReload(version: ver)
    }

    // MARK: - Single Instance Enforcement

    private func isAnotherInstanceRunning() -> Bool {
        let bundleID = Bundle.main.bundleIdentifier ?? "vn.textvn.app"
        let running = NSRunningApplication.runningApplications(withBundleIdentifier: bundleID)
        let currentPID = ProcessInfo.processInfo.processIdentifier
        return running.contains { $0.processIdentifier != currentPID }
    }

    @objc private func handleOpenEmojiBrowserNotification() {
        DispatchQueue.main.async { [weak self] in
            self?.openEmojiBrowser()
        }
    }

    @objc private func handleAwakeNotification() {
        DispatchQueue.main.async { [weak self] in
            self?.showSettingsWindow()
        }
    }

    // MARK: - Status Item & Badge Drawing

    private func setupStatusItem() {
        statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        isVietnameseMode = configStore.config.enabled
        updateStatusIcon()
        let menu = NSMenu(title: "TextVN")
        menu.delegate = self // menuNeedsUpdate → làm mới mục "app đang gõ" (F3-8)
        statusItem?.menu = menu
        rebuildMenu()
    }

    /// Tên SF Symbol template theo trạng thái (P2-4 §1): badge `vn-on`/`vn-off`/`error`.
    /// Dùng symbol template (không vẽ bitmap) → tự hợp theme sáng/tối, không lệch màu.
    static func badgeSymbolName(isVietnamese: Bool, hasError: Bool) -> String {
        if hasError { return "exclamationmark.triangle" }
        return isVietnamese ? "keyboard" : "keyboard.badge.ellipsis"
    }

    private func updateStatusIcon() {
        guard let button = statusItem?.button else { return }
        let symbol = Self.badgeSymbolName(isVietnamese: isVietnameseMode, hasError: crashCount > 0)
        // Tên symbol lạ (macOS cũ hơn) → fallback `keyboard` để icon không biến mất.
        let image = NSImage(systemSymbolName: symbol, accessibilityDescription: nil)
            ?? NSImage(systemSymbolName: "keyboard", accessibilityDescription: nil)
        image?.isTemplate = true
        button.image = image
        button.imagePosition = .imageLeft
        button.title = isVietnameseMode ? " [V]" : " [E]"
        // Template chỉ đổi màu qua contentTintColor (không phải bitmap vẽ tay).
        // 0.2.14: màu khớp hệ icon V/E 3 nền tảng (ui-spec §Icons) — V hồng-tím
        // (#C2185B ≈ systemPink), E xanh dương (#0288D1 ≈ systemBlue); trước đây
        // dùng accent/secondary nên macOS lệch màu so với Windows/Linux.
        if crashCount > 0 {
            button.contentTintColor = .systemOrange
        } else {
            button.contentTintColor = isVietnameseMode ? .systemPink : .systemBlue
        }
        button.toolTip = UiStrings.fmt(
            UiStrings.trayTipMac,
            ["mode": isVietnameseMode ? UiStrings.trayModeViMac : UiStrings.trayModeEnMac]
        )
    }

    // MARK: - Context Menu (P2-4 §1 — menu bar)

    /// Menu mở lại mỗi lần bấm → mục "app đang gõ" luôn đúng app foreground
    /// (F3-8). Không dựng lại `NSMenu` mới (statusItem giữ nguyên instance).
    public func menuNeedsUpdate(_ menu: NSMenu) {
        refreshForegroundApp()
        rebuildMenu()
    }

    private func rebuildMenu() {
        guard let menu = statusItem?.menu else { return }
        menu.removeAllItems()
        populate(menu)
    }

    /// Menu 10 mục (P2-4 §1, mirror P1-4 §1): thêm submenu "Dấu" + mục
    /// "Bật tiếng Việt cho <app>" (per-app — F3-8).
    private func populate(_ menu: NSMenu) {
        // 1. Bật/Tắt tiếng Việt
        let toggleItem = NSMenuItem(
            title: isVietnameseMode ? "✓ " + UiStrings.langVi : "  " + UiStrings.langEn,
            action: #selector(toggleVietnameseMode),
            keyEquivalent: ""
        )
        toggleItem.target = self
        menu.addItem(toggleItem)
        menu.addItem(NSMenuItem.separator())

        // 2. Chế độ gõ (Submenu)
        let methodItem = NSMenuItem(title: UiStrings.menuTypingMode, action: nil, keyEquivalent: "")
        let methodMenu = NSMenu(title: UiStrings.menuTypingMode)
        let methods = [
            (UiStrings.methodLabels[0], "telex"),
            (UiStrings.methodLabels[1], "vni"),
            (UiStrings.methodLabels[2], "viqr"),
            ("Microsoft (Simple)", "simple_telex")
        ]
        for (name, id) in methods {
            let mItem = NSMenuItem(title: name, action: #selector(selectMethod(_:)), keyEquivalent: "")
            mItem.target = self
            mItem.representedObject = id
            mItem.state = (configStore.config.method == id) ? .on : .off
            methodMenu.addItem(mItem)
        }
        methodItem.submenu = methodMenu
        menu.addItem(methodItem)

        // 3. Bảng mã (Submenu)
        let charsetItem = NSMenuItem(title: UiStrings.menuCharset, action: nil, keyEquivalent: "")
        let charsetMenu = NSMenu(title: UiStrings.menuCharset)
        let charsets = [
            (UiStrings.charsetLabels[0], "unicode_precomposed"),
            (UiStrings.charsetLabels[2], "tcvn3"),
            (UiStrings.charsetLabels[3], "vni_windows"),
            (UiStrings.charsetLabels[1], "unicode_decomposed")
        ]
        for (name, id) in charsets {
            let cItem = NSMenuItem(title: name, action: #selector(selectCharset(_:)), keyEquivalent: "")
            cItem.target = self
            cItem.representedObject = id
            cItem.state = (configStore.config.output_charset == id) ? .on : .off
            charsetMenu.addItem(cItem)
        }
        charsetItem.submenu = charsetMenu
        menu.addItem(charsetItem)

        // 4. Dấu (Submenu) — nhãn khớp ui-spec §2 (Dấu mới/Dấu cũ — F3-8).
        let diacriticItem = NSMenuItem(title: UiStrings.menuDiacritic, action: nil, keyEquivalent: "")
        let diacriticMenu = NSMenu(title: UiStrings.menuDiacritic)
        let diacritics = [
            (UiStrings.radioDiacriticNew, "new"),
            (UiStrings.radioDiacriticOld, "old")
        ]
        for (name, id) in diacritics {
            let dItem = NSMenuItem(title: name, action: #selector(selectDiacritic(_:)), keyEquivalent: "")
            dItem.target = self
            dItem.representedObject = id
            dItem.state = (configStore.config.diacritic_style == id) ? .on : .off
            diacriticMenu.addItem(dItem)
        }
        diacriticItem.submenu = diacriticMenu
        menu.addItem(diacriticItem)
        menu.addItem(NSMenuItem.separator())

        // 5. Quyền Accessibility
        let axTrusted = AXIsProcessTrusted()
        let axItem = NSMenuItem(
            title: axTrusted ? UiStrings.menuAxGrantedMac : UiStrings.menuAxRequestMac,
            action: #selector(checkAccessibilityPermission),
            keyEquivalent: ""
        )
        axItem.target = self
        menu.addItem(axItem)

        // 6. App đang gõ + bật/tắt riêng cho app đó (state per-app — F3-8).
        let appItem = NSMenuItem(
            title: UiStrings.fmt(UiStrings.menuViForApp, ["app": lastFrontAppName]),
            action: #selector(toggleFrontApp),
            keyEquivalent: ""
        )
        appItem.target = self
        appItem.representedObject = lastFrontAppID ?? ""
        appItem.state = frontAppEnabled ? .on : .off
        appItem.isEnabled = lastFrontAppID != nil
        menu.addItem(appItem)

        // 6b. Math & Science (P11) — checkable, nguồn sự thật duy nhất là
        // `configStore.config.math.enabled` (SettingsView đọc/ghi cùng khoá → luôn khớp).
        let mathItem = NSMenuItem(
            title: UiStrings.nameMathScience,
            action: #selector(toggleMathMode(_:)),
            keyEquivalent: ""
        )
        mathItem.target = self
        mathItem.state = configStore.config.math.enabled ? .on : .off
        menu.addItem(mathItem)

        // 6c. EMOJI-6e: Bảng Emoji đầy đủ (toàn bộ nhóm + khung chi tiết + tài liệu).
        let emojiBrowserItem = NSMenuItem(
            title: UiStrings.menuEmojiBrowser,
            action: #selector(openEmojiBrowser),
            keyEquivalent: ""
        )
        emojiBrowserItem.target = self
        menu.addItem(emojiBrowserItem)

        // 7. Cài đặt...
        let settingsItem = NSMenuItem(title: UiStrings.menuSettings, action: #selector(openSettings), keyEquivalent: ",")
        settingsItem.target = self
        menu.addItem(settingsItem)

        // 7b. Chẩn đoán & xuất log... — đặt thẳng ở cấp 1 menu bar (1 chạm, khớp Windows).
        let diagItem = NSMenuItem(title: UiStrings.menuDiagDots, action: #selector(runDiagnosticsExport), keyEquivalent: "")
        diagItem.target = self
        menu.addItem(diagItem)

        // 8. Sức khỏe
        let healthItem = NSMenuItem(title: UiStrings.menuHealthMac, action: #selector(showHealth), keyEquivalent: "")
        healthItem.target = self
        menu.addItem(healthItem)
        menu.addItem(NSMenuItem.separator())

        // 9. Gỡ cài đặt...
        let uninstallItem = NSMenuItem(title: UiStrings.menuUninstallDotsMac, action: #selector(promptUninstall), keyEquivalent: "")
        uninstallItem.target = self
        menu.addItem(uninstallItem)

        // 10. Thông tin
        let aboutItem = NSMenuItem(title: UiStrings.titleAbout, action: #selector(showAbout), keyEquivalent: "")
        aboutItem.target = self
        menu.addItem(aboutItem)
        menu.addItem(NSMenuItem.separator())

        // 11. Thoát
        let quitItem = NSMenuItem(title: UiStrings.menuQuit, action: #selector(quitApp), keyEquivalent: "q")
        quitItem.target = self
        menu.addItem(quitItem)
    }

    /// Trạng thái hiệu dụng của app foreground: override per-app (nếu có) →
    /// mặc định theo toggle toàn cục (mirror IMK: `appStates[app] ?? viEnabled`).
    private var frontAppEnabled: Bool {
        guard let appID = lastFrontAppID else { return isVietnameseMode }
        return ipcServer.appState(for: appID) ?? isVietnameseMode
    }

    /// Nhớ app foreground gần nhất KHÔNG phải TextVN. Lúc người dùng bấm status
    /// item, app này là foreground — cùng vấn đề Windows tray gặp với taskbar
    /// (R3-6), nên phải nhớ từ notification `didActivateApplication`.
    func rememberForegroundApp(_ app: NSRunningApplication) {
        let ownBundleID = Bundle.main.bundleIdentifier ?? "vn.textvn.app"
        if app.bundleIdentifier == ownBundleID { return }
        let id = Self.normalizeAppID(
            bundleID: app.bundleIdentifier,
            executableName: app.executableURL?.lastPathComponent
        )
        guard id != "unknown" else { return }
        lastFrontAppID = id
        lastFrontAppName = app.localizedName ?? id
    }

    /// Cùng quy tắc `FieldDetect.normalizeAppID` (IMK — P2-3 §1): bundle id
    /// lowercase, fallback executable basename. `app_id` 2 phía PHẢI khớp nhau.
    static func normalizeAppID(bundleID: String?, executableName: String?) -> String {
        if let bundleID, !bundleID.isEmpty {
            return bundleID.lowercased()
        }
        if let executableName, !executableName.isEmpty {
            return (executableName as NSString).lastPathComponent.lowercased()
        }
        return "unknown"
    }

    private func refreshForegroundApp() {
        if let app = NSWorkspace.shared.frontmostApplication {
            rememberForegroundApp(app)
        }
    }

    private func updateMenuState() {
        rebuildMenu()
    }

    // MARK: - Actions

    @objc private func runDiagnosticsExport() {
        SettingsView.exportDiagnosticsReport()
    }

    /// P11: bật/tắt Math & Science từ menu bar — ghi config + broadcast ConfigReload
    /// cho IMK nạp lại ngay; SettingsView đang mở tự đồng bộ vì cùng đọc configStore.
    @objc func toggleMathMode(_ sender: NSMenuItem) {
        configStore.config.math.enabled.toggle()
        configStore.persist()
        IpcServer.shared.broadcastConfigReload(version: UInt64(Date().timeIntervalSince1970))
        sender.state = configStore.config.math.enabled ? .on : .off
    }

    @objc public func toggleVietnameseMode() {
        isVietnameseMode.toggle()
        configStore.config.enabled = isVietnameseMode
        configStore.persist()
        let ver = UInt64(Date().timeIntervalSince1970)
        // "*" = toàn cục, IMK nay nhận đúng quy ước này (review R3 F3-1).
        ipcServer.broadcastStateUpdate(appID: IpcServer.globalAppID, enabled: isVietnameseMode, version: ver)
        ipcServer.broadcastConfigReload(version: ver)
        updateMenuState()
    }

    /// Trạng thái toàn cục hiện tại — cho SettingsView toggle UiStrings.chkVietnamese
    /// (0.2.14: nhãn + hành vi khớp Windows/Linux từng chữ).
    public var vietnameseModeEnabled: Bool { isVietnameseMode }

    /// Đặt trạng thái toàn cục từ SettingsView; cùng đường đi với menu
    /// (`toggleVietnameseMode`) để IMK + menu + config luôn đồng bộ.
    public func setVietnameseMode(_ enabled: Bool) {
        guard enabled != isVietnameseMode else { return }
        toggleVietnameseMode()
    }

    @objc private func selectMethod(_ sender: NSMenuItem) {
        if let id = sender.representedObject as? String {
            configStore.config.method = id
            configStore.persist()
            ipcServer.broadcastConfigReload(version: UInt64(Date().timeIntervalSince1970))
            updateMenuState()
        }
    }

    @objc private func selectCharset(_ sender: NSMenuItem) {
        if let id = sender.representedObject as? String {
            configStore.config.output_charset = id
            configStore.persist()
            ipcServer.broadcastConfigReload(version: UInt64(Date().timeIntervalSince1970))
            updateMenuState()
        }
    }

    @objc private func selectDiacritic(_ sender: NSMenuItem) {
        if let id = sender.representedObject as? String {
            configStore.config.diacritic_style = id
            configStore.persist()
            ipcServer.broadcastConfigReload(version: UInt64(Date().timeIntervalSince1970))
            updateMenuState()
        }
    }

    /// Bật/tắt gõ tiếng Việt cho RIÊNG app đang gõ (state per-app — F3-8).
    /// Trạng thái giữ trong bộ nhớ IPC server (macOS chưa có `state.json` per-app
    /// — parity-checklist ghi rõ); IMK áp theo `app_id` qua `StateUpdate`.
    @objc private func toggleFrontApp(_ sender: NSMenuItem) {
        guard let appID = sender.representedObject as? String, !appID.isEmpty else { return }
        let newValue = !frontAppEnabled
        ipcServer.broadcastStateUpdate(
            appID: appID, enabled: newValue, version: UInt64(Date().timeIntervalSince1970))
        updateMenuState()
    }

    @objc private func checkAccessibilityPermission() {
        if !AXIsProcessTrusted() {
            let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")!
            NSWorkspace.shared.open(url)
        } else {
            let alert = NSAlert()
            alert.messageText = UiStrings.lblAccessibilityMac
            alert.informativeText = UiStrings.axGrantedBodyMac
            alert.alertStyle = .informational
            alert.runModal()
        }
    }

    @objc public func openSettings() {
        showSettingsWindow()
    }

    /// EMOJI-6e: mở cửa sổ "Bảng Emoji đầy đủ" (SwiftUI `EmojiBrowserView` qua C ABI dùng chung).
    @objc public func openEmojiBrowser() {
        if emojiBrowserWindow == nil {
            let hosting = NSHostingView(rootView: EmojiBrowserView())
            let win = NSWindow(
                contentRect: NSRect(origin: .zero, size: NSSize(width: 600, height: 480)),
                styleMask: [.titled, .closable, .miniaturizable],
                backing: .buffered,
                defer: false
            )
            win.center()
            win.title = UiStrings.titleEmojiBrowser
            win.contentView = hosting
            win.isReleasedWhenClosed = false
            emojiBrowserWindow = win
        }
        emojiBrowserWindow?.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }

    public func showSettingsWindow() {
        if settingsWindow == nil {
            let view = SettingsView(
                store: configStore,
                onClose: { [weak self] in self?.settingsWindow?.close() },
                onExpandedChange: { [weak self] expanded in self?.resizeSettingsWindow(expanded: expanded) }
            )
            let hosting = NSHostingView(rootView: view)
            let initial = SettingsView.contentSize(expanded: false)
            let win = NSWindow(
                contentRect: NSRect(origin: .zero, size: initial),
                styleMask: [.titled, .closable, .miniaturizable],
                backing: .buffered,
                defer: false
            )
            win.center()
            win.title = UiStrings.titleSettings
            win.contentView = hosting
            win.isReleasedWhenClosed = false
            settingsWindow = win
        }

        settingsWindow?.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }

    /// Đổi cỡ cửa sổ theo Mở rộng/Thu nhỏ, giữ nguyên mép trên (review R3 F3-2).
    private func resizeSettingsWindow(expanded: Bool) {
        guard let win = settingsWindow else { return }
        let content = NSRect(origin: .zero, size: SettingsView.contentSize(expanded: expanded))
        var frame = win.frameRect(forContentRect: content)
        frame.origin.x = win.frame.origin.x
        frame.origin.y = win.frame.maxY - frame.height
        win.setFrame(frame, display: true, animate: true)
    }

    @objc private func showHealth() {
        let alert = NSAlert()
        alert.messageText = UiStrings.titleHealthMac
        let imkPids = Self.imkProcessIds(from: NSWorkspace.shared.runningApplications)
        let heartbeatURL = FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent("Library/Application Support/TextVN/im-heartbeat.json")
        let status = """
        • Phiên bản: \(AppInfo.displayVersion)
        • IPC Socket: \(IpcServer.defaultSocketURL().path)
        • Trạng thái IPC: \(ipcServer.isRunning ? UiStrings.healthRunningMac : UiStrings.healthNotActivatedMac)
        • Số client kết nối: \(ipcServer.connectedClientsCount)
        • IMK (vn.textvn.im): \(imkPids.isEmpty ? UiStrings.healthNoProcessMac : imkPids.map { String($0) }.joined(separator: ", "))
        • Heartbeat IMK: \(Self.heartbeatSummary(fileURL: heartbeatURL))
        • Quyền Accessibility: \(AXIsProcessTrusted() ? UiStrings.healthGrantedMac : UiStrings.healthNotGrantedMac)
        • Tự khởi động cùng OS: \(autostartManager.isAutostartEnabled() ? UiStrings.healthEnabledMac : UiStrings.healthOffMac)
        """
        alert.informativeText = status
        alert.alertStyle = .informational
        alert.runModal()
    }

    /// PID các tiến trình TextVN-IM đang chạy (bundle `vn.textvn.im`) — P2-4 §6.
    /// Best-effort: macOS có thể không liệt kê IMK trong `runningApplications`
    /// (tiến trình do `imklaunchagent` spawn) → trả rỗng thay vì crash.
    static func imkProcessIds(from apps: [NSRunningApplication]) -> [pid_t] {
        apps.filter { $0.bundleIdentifier == "vn.textvn.im" }
            .map { $0.processIdentifier }
            .sorted()
    }

    /// Tóm tắt heartbeat file do TextVN-IM ghi 5s/lần (P2-4 §6).
    static func heartbeatSummary(fileURL: URL, now: Date = Date()) -> String {
        guard let data = try? Data(contentsOf: fileURL),
              let obj = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any],
              let pid = obj["pid"] as? Int,
              let ts = obj["timestamp_ms"] as? Double else {
            return UiStrings.heartbeatNoneMac
        }
        let age = max(0, now.timeIntervalSince1970 * 1000 - ts) / 1000
        return UiStrings.fmt(
            UiStrings.heartbeatLineMac,
            ["pid": String(pid), "age": String(format: "%.0f", age), "warn": age > 15 ? " ⚠️" : ""]
        )
    }

    @objc private func promptUninstall() {
        let alert = NSAlert()
        alert.messageText = UiStrings.uninstallAskTitleMac
        alert.informativeText = UiStrings.uninstallAskBodyMac
        alert.addButton(withTitle: UiStrings.btnCancel)
        alert.addButton(withTitle: UiStrings.menuUninstall)
        alert.alertStyle = .warning

        guard alert.runModal() == .alertSecondButtonReturn else { return }

        // R2-51: chép script ra thư mục tạm TRƯỚC — bước gỡ xoá chính TextVN.app
        // (uninstall-check.sh nằm trong đó) — rồi CHỜ kết quả và báo cho người dùng.
        guard let workDir = Self.stageUninstallScripts(
            resources: Bundle.main.bundlePath + "/Contents/Resources"
        ) else {
            Self.showAlert(
                title: UiStrings.titleUninstallFailedMac,
                text: UiStrings.uninstallScriptMissingMac,
                style: .critical
            )
            return
        }
        // Login Item qua SMAppService (BTM) không bị script xoá plist gỡ theo —
        // phải unregister từ chính app trước khi xoá bundle (review R3 F3-7a).
        let hadAutostart = autostartManager.isAutostartConfigured()
        try? autostartManager.setAutostart(enabled: false)
        let adminTargets = Self.adminUninstallTargets(
            paths: Self.systemScopeBundles, uid: getuid(),
            owner: Self.ownerUID(of:),
            parentWritable: { FileManager.default.isWritableFile(atPath: ($0 as NSString).deletingLastPathComponent) }
        )
        let forgetSystemReceipt = FileManager.default.fileExists(atPath: Self.systemReceipt)
        DispatchQueue.global(qos: .userInitiated).async {
            let outcome = Self.runUninstall(
                workDir: workDir, adminTargets: adminTargets, forgetSystemReceipt: forgetSystemReceipt
            )
            try? FileManager.default.removeItem(at: workDir)
            DispatchQueue.main.async { [weak self] in
                self?.finishUninstall(outcome, restoreAutostart: hadAutostart)
            }
        }
    }

    // MARK: - Uninstall (R2-51)

    /// Bundle cài cho MỌI người dùng (`distribution.xml` bật enable_localSystem).
    static let systemScopeBundles = ["/Applications/TextVN.app", "/Library/Input Methods/TextVN-IM.app"]
    /// Receipt pkg trên volume hệ thống — `pkgutil --forget` cần root.
    static let systemReceipt = "/var/db/receipts/vn.textvn.pkg.plist"

    enum UninstallOutcome: Equatable {
        case succeeded
        /// Người dùng huỷ hộp thoại quyền quản trị — chưa xoá gì cấp hệ thống.
        case cancelled
        case failed(log: String)
    }

    /// Bundle cần quyền admin để xoá: tồn tại và KHÔNG thuộc người dùng hiện tại
    /// (pkg cài cho mọi người dùng → root) hoặc thư mục cha không ghi được.
    static func adminUninstallTargets(
        paths: [String], uid: uid_t,
        owner: (String) -> uid_t?, parentWritable: (String) -> Bool
    ) -> [String] {
        paths.filter { path in
            guard let pathOwner = owner(path) else { return false } // không tồn tại
            return pathOwner != uid || !parentWritable(path)
        }
    }

    static func ownerUID(of path: String) -> uid_t? {
        guard let attrs = try? FileManager.default.attributesOfItem(atPath: path),
              let owner = attrs[.ownerAccountID] as? NSNumber
        else { return nil }
        return owner.uint32Value
    }

    /// Lệnh chạy DƯỚI ROOT: chỉ gồm đường dẫn cố định (không chạy file nào người dùng
    /// ghi được bằng root). `nil` = không cần quyền admin.
    static func adminUninstallCommand(targets: [String], forgetSystemReceipt: Bool) -> String? {
        var steps: [String] = []
        if !targets.isEmpty {
            steps.append("/bin/rm -rf " + targets.map { shellQuote($0) }.joined(separator: " "))
        }
        if forgetSystemReceipt {
            steps.append("{ /usr/sbin/pkgutil --forget vn.textvn.pkg >/dev/null 2>&1 || true; }")
        }
        return steps.isEmpty ? nil : steps.joined(separator: " && ")
    }

    /// `do shell script … with administrator privileges` — macOS tự hiện hộp thoại
    /// xin mật khẩu quản trị.
    static func adminAppleScript(command: String) -> String {
        let escaped = command
            .replacingOccurrences(of: "\\", with: "\\\\")
            .replacingOccurrences(of: "\"", with: "\\\"")
        return "do shell script \"\(escaped)\" with administrator privileges"
    }

    static func shellQuote(_ text: String) -> String {
        "'" + text.replacingOccurrences(of: "'", with: "'\\''") + "'"
    }

    /// Chép uninstall_macos.sh + uninstall-check.sh ra thư mục tạm riêng (0700).
    static func stageUninstallScripts(resources: String) -> URL? {
        let fm = FileManager.default
        let script = resources + "/uninstall_macos.sh"
        guard fm.fileExists(atPath: script) else { return nil }
        let dir = fm.temporaryDirectory
            .appendingPathComponent("TextVN-uninstall-\(UUID().uuidString)", isDirectory: true)
        do {
            try fm.createDirectory(
                at: dir, withIntermediateDirectories: true, attributes: [.posixPermissions: 0o700])
            try fm.copyItem(atPath: script, toPath: dir.appendingPathComponent("uninstall_macos.sh").path)
            let check = resources + "/uninstall-check.sh"
            if fm.fileExists(atPath: check) {
                try fm.copyItem(atPath: check, toPath: dir.appendingPathComponent("uninstall-check.sh").path)
            }
            return dir
        } catch {
            try? fm.removeItem(at: dir)
            return nil
        }
    }

    /// Chạy nền (không chặn main thread khi hộp thoại admin đang mở).
    static func runUninstall(workDir: URL, adminTargets: [String], forgetSystemReceipt: Bool) -> UninstallOutcome {
        var log = ""
        if let command = adminUninstallCommand(targets: adminTargets, forgetSystemReceipt: forgetSystemReceipt) {
            let admin = runProcess("/usr/bin/osascript", ["-e", adminAppleScript(command: command)])
            if admin.status != 0 {
                // -128 = người dùng bấm Huỷ ở hộp thoại quyền quản trị.
                if admin.output.contains("-128") { return .cancelled }
                return .failed(log: admin.output)
            }
        }
        // Phần per-user: chạy bằng CHÍNH người dùng, từ bản chép ra (bundle sắp bị xoá).
        var env = ProcessInfo.processInfo.environment
        env["TEXTVN_UNINSTALL_CHECK"] = workDir.appendingPathComponent("uninstall-check.sh").path
        let user = runProcess(
            "/bin/bash", [workDir.appendingPathComponent("uninstall_macos.sh").path, "--from-app"],
            environment: env
        )
        log += user.output
        return user.status == 0 ? .succeeded : .failed(log: log)
    }

    private static func runProcess(
        _ executable: String, _ arguments: [String], environment: [String: String]? = nil
    ) -> (status: Int32, output: String) {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: executable)
        process.arguments = arguments
        if let environment { process.environment = environment }
        let pipe = Pipe()
        process.standardOutput = pipe
        process.standardError = pipe
        do {
            try process.run()
        } catch {
            return (-1, error.localizedDescription)
        }
        // Đọc hết trước khi chờ — pipe đầy thì tiến trình con kẹt ở write.
        let data = pipe.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()
        return (process.terminationStatus, String(decoding: data, as: UTF8.self))
    }

    /// Vài dòng cuối của log (chỉ đường dẫn/trạng thái — script không in nội dung gõ, S2).
    static func logTail(_ log: String, lines: Int = 12) -> String {
        log.split(separator: "\n", omittingEmptySubsequences: true).suffix(lines).joined(separator: "\n")
    }

    private func finishUninstall(_ outcome: UninstallOutcome, restoreAutostart: Bool) {
        switch outcome {
        case .succeeded:
            Self.showAlert(
                title: UiStrings.titleUninstalledMac,
                text: UiStrings.uninstallDoneMac,
                style: .informational
            )
            NSApp.terminate(nil)
        case .cancelled:
            if restoreAutostart { try? autostartManager.setAutostart(enabled: true) }
            Self.showAlert(
                title: UiStrings.titleUninstallCancelledMac,
                text: UiStrings.uninstallCancelledMac,
                style: .warning
            )
        case let .failed(log):
            Self.showAlert(
                title: UiStrings.titleUninstallIncompleteMac,
                text: UiStrings.fmt(UiStrings.uninstallIncompleteMac, ["log": Self.logTail(log)]),
                style: .critical
            )
            NSApp.terminate(nil)
        }
    }

    private static func showAlert(title: String, text: String, style: NSAlert.Style) {
        let alert = NSAlert()
        alert.messageText = title
        alert.informativeText = text
        alert.alertStyle = style
        alert.runModal()
    }

    @objc private func showAbout() {
        let alert = NSAlert()
        alert.messageText = AppInfo.aboutTitle
        alert.informativeText = AppInfo.aboutMessage
        alert.alertStyle = .informational
        alert.runModal()
    }

    @objc public func quitApp() {
        ipcServer.stop()
        NSApp.terminate(nil)
    }

    // MARK: - IpcServerDelegate

    public func ipcServer(_ server: IpcServer, didToggleViEn appID: String, enabled: Bool) {
        // IpcServer đã chuẩn hoá "" (IMK bản cũ) về "*" — một quy ước (review R3 F3-1).
        if appID == IpcServer.globalAppID {
            self.isVietnameseMode = enabled
            self.configStore.config.enabled = enabled
            self.configStore.persist()
            // Đồng bộ `opts.enabled` của MỌI IMK (engine đọc config). Thiếu bước
            // này, bật VN bằng Ctrl+Shift+Space sau khi config tắt sẽ không gõ
            // được (IMK chỉ đổi `ctx.enabled`, engine còn gate theo config).
            server.broadcastConfigReload(version: UInt64(Date().timeIntervalSince1970))
        }
    }

    public func ipcServer(_ server: IpcServer, didReceiveCrashReport code: UInt32, count: UInt32) {
        NSLog("[TextVN] Received crash report: code=%u count=%u", code, count)
        // B11: bỏ qua `count` từ client làm badge lệch; lấy max để "đã lỗi" chỉ
        // bật lên, không tăng giả khi nhận report trùng.
        crashCount = max(crashCount, count == 0 ? 1 : count)
        updateStatusIcon()
    }

    /// MATH-2: thứ tự xoay vòng chế độ đầu ra Math thống nhất với `session/src/pipeline.rs` và `tray/src/svc.rs`:
    /// `AutoByApp → Normal → Latex → UnicodeMath → Typst → AutoByApp`.
    public static func nextMathOutputMode(_ current: String) -> String {
        switch current {
        case "AutoByApp": return "Normal"
        case "Normal": return "Latex"
        case "Latex": return "UnicodeMath"
        case "UnicodeMath": return "Typst"
        case "Typst": return "AutoByApp"
        default: return "Normal"
        }
    }

    public func ipcServerDidToggleMath(_ server: IpcServer) {
        configStore.config.math.enabled.toggle()
        configStore.persist()
        server.broadcastConfigReload(version: UInt64(Date().timeIntervalSince1970))
        updateMenuState()
    }

    public func ipcServerDidCycleMathMode(_ server: IpcServer) {
        configStore.config.math.output_mode = Self.nextMathOutputMode(configStore.config.math.output_mode)
        configStore.persist()
        server.broadcastConfigReload(version: UInt64(Date().timeIntervalSince1970))
        updateMenuState()
    }
}
