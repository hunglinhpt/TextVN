// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-17a/b/c — TSF chạy bằng `textvn-session` (P0-6 §6 bước 5), mặc định từ 0.2.100; SF-23b gỡ mã cũ +
//! bóng ⇒ đây là đường gõ DUY NHẤT (biến `TEXTVN_SESSION_LEGACY`/`_SHADOW`/`_DRIVE` không còn tác dụng).
//!
//! TSF là Rust ⇒ dùng `textvn_session::Session` trực tiếp (không qua C ABI). Session quyết định MỌI thứ của
//! phím (biến đổi, chốt, xoá, ăn/forward, chế độ); adapter chỉ đổi chuỗi lệnh của MỘT sự kiện thành
//! [`CompositionPlan`] rồi áp bằng đường áp đã cứng hoá (`edit_session::apply_plan_inner`:
//! hoàn tác A9, nới composition R2-128, R2-103). Phần thuần ở đây (không TSF) test được trên mọi OS.
//!
//! Chữ mờ / bảng Trợ lý / timer / IPC của session: lát 17b (`edit_session.rs`) — xem
//! `coordination/changes/SF-17.md`.

use textvn_session::compose::{ComposePolicy, CompositionPlan};
use textvn_session::{Caps, Session, SessionCommand};

/// Session điều khiển TSF của một luồng UI.
pub struct Drive {
    pub session: Session,
    /// LOOP-5d: bộ đệm lệnh tái dùng qua các sự kiện TSF (`event_into` + pool chuỗi).
    pub cmds: textvn_session::Commands,
}

impl Drive {
    /// Session có engine, chính sách TSF, cài đặt Trợ lý theo config.
    pub fn new(config_json: Option<&str>) -> Self {
        // ENT-POLICY-1: cấu hình hiệu lực = người dùng + chính sách quản trị toàn máy.
        let cfg = textvn_config::policy::effective_config(config_json)
            .or_else(|_| textvn_config::policy::effective_config(None))
            .unwrap_or_default();
        // E124: engine + Trợ lý từ MỘT config (`Session::with_config`).
        let session = Session::with_config(Caps::none(), ComposePolicy::TSF, cfg);
        Self {
            session,
            cmds: textvn_session::Commands::new(),
        }
    }

    /// Config đổi (tray/IPC) ⇒ nạp lại engine + Trợ lý; config hỏng ⇒ giữ cũ (P0-3 §1.3).
    pub fn reload_config(&mut self, config_json: &str) {
        if let Ok(cfg) = textvn_config::policy::effective_config(Some(config_json)) {
            self.session.configure(cfg);
        }
    }

    /// E130 (G19): drain hồ sơ học của engine TRONG session (`{"words":..,"corrections":..}`, `"{}"` = không có gì
    /// mới) — TSF gửi lên khay (`StyleUpdate`, khay gộp vào `config.json`), như Linux/macOS lưu qua
    /// `ime_session_style_persist`. Trước SF-23b chỉ mã cũ drain (engine riêng của luồng) ⇒ session điều khiển
    /// (mặc định từ 0.2.100) học mà không bao giờ lưu.
    pub fn style_drain_json(&mut self) -> String {
        self.session
            .host_mut()
            .map_or_else(|| "{}".to_owned(), |h| h.engine_mut().style_drain_json())
    }

    /// SEL-5b (G19a): cộng `n` lỗi vừa áp từ kiểm tra vùng chọn vào Dream RSI của engine TRONG session —
    /// đi ra khay qua cùng drain (`rsi_delta.sel_fixes`) như mọi bộ đếm (cùng thân với
    /// `ime_session_note_sel_fixes` của Linux/macOS — G22).
    pub fn note_sel_fixes(&mut self, n: u64) {
        if let Some(h) = self.session.host_mut() {
            h.engine_mut().note_sel_fixes(n);
        }
    }

    /// E142 (G19): ghi cặp sai→đúng người dùng vừa CHẤP NHẬN (Trợ lý / kiểm tra vùng chọn) vào engine
    /// TRONG session — engine duy nhất được drain lên khay (E130). Trước đây ghi vào engine cũ
    /// (`EngineSession`, không còn drain) ⇒ cặp sửa bị mất.
    pub fn style_note_correction(&mut self, from: &str, to: &str) {
        if let Some(h) = self.session.host_mut() {
            h.engine_mut().style_note_correction(from, to);
        }
    }
}

/// R2-120h/E130: phím nào được đếm cho nhịp drain dữ liệu học (mỗi 20 phím) — chữ in được và Backspace không kèm
/// Ctrl/Alt/Win, như mã cũ (`KeyKind::Char | Backspace`; chord không bao giờ tới edit session — một nguồn phân
/// loại `textvn_session::compose::KeyKind`).
#[must_use]
pub fn counts_for_style_drain(vk: u32, ch: u32, mods: u32) -> bool {
    use textvn_ffi::{MOD_ALT, MOD_CTRL, MOD_SUPER};
    use textvn_session::compose::KeyKind;
    mods & (MOD_CTRL | MOD_ALT | MOD_SUPER) == 0
        && matches!(
            KeyKind::classify_with_mods(vk, ch, mods),
            KeyKind::Char(_) | KeyKind::Backspace
        )
}

/// E176: Chỉ đọc 256 ký tự trước caret qua COM (`GetText(256)`) trên phím THỰC SỰ tiêu thụ
/// `SessionEvent::Surrounding`: Ctrl+Space, Ctrl+Z (hoàn tác), hoặc ký tự ranh giới không phải
/// chữ/số khi tự sửa inline Mode 2 đang bật. Timer và AssistAction vẫn tự đọc surrounding riêng.
#[must_use]
pub fn should_feed_surrounding_on_key(vk: u32, ch: u32, mods: u32, assist_auto_fix: bool) -> bool {
    use textvn_session::assist::{undo_key, UndoKey};
    use textvn_session::compose::KeyKind;
    if undo_key(vk, mods, false) == UndoKey::Undo {
        return true;
    }
    let kind = KeyKind::classify_with_mods(vk, ch, mods);
    if kind == KeyKind::CtrlSpace {
        return true;
    }
    if assist_auto_fix {
        if let KeyKind::Char(c) = kind {
            return !c.is_alphanumeric();
        }
    }
    false
}

/// Lệnh của MỘT sự kiện session, đổi sang việc TSF phải làm.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Applied {
    /// Kế hoạch composition theo đúng thứ tự (thường 0 hoặc 1; 2 khi chốt từ rồi mở preedit mới).
    pub plans: Vec<CompositionPlan>,
    /// `Some(true)` = ăn phím, `Some(false)` = phím tới app, `None` = sự kiện không phải phím.
    pub eaten: Option<bool>,
    /// Chế độ Việt/Anh mới (phím chuyển).
    pub mode: Option<bool>,
    /// Preedit (composition) sau sự kiện: `Some(chữ)` khi session vừa đặt preedit; `Some(rỗng)` khi đóng.
    pub preedit_after: Option<Vec<char>>,
}

fn plan(delete_before: u16, text: Option<Vec<char>>, end: bool, eaten: bool) -> CompositionPlan {
    CompositionPlan {
        delete_before,
        text,
        end,
        eaten,
        cursor_left: 0,
        reset_engine: false,
    }
}

/// Chuỗi lệnh của một sự kiện ⇒ kế hoạch TSF. `composing` = TIP đang giữ composition trước sự kiện.
///
/// Luật (P0-6 §3, R2-165/R2-167): ≤ 1 `DeleteBefore` → `Commit` (đóng composition với chữ chốt) →
/// `SetPreedit` (mở/cập nhật composition; rỗng = ẩn). Commit khi không có composition = chèn rồi đóng ngay
/// (bản sửa của Trợ lý, hoàn tác) — `apply_plan_inner` mở composition tạm rồi kết thúc.
#[must_use]
pub fn plan_from_commands(cmds: &[SessionCommand], composing: bool) -> Applied {
    let mut out = Applied::default();
    let mut delete = 0u16;
    let mut commit: Option<Vec<char>> = None;
    let mut preedit: Option<Vec<char>> = None;
    let mut caret_left = 0u16;
    for c in cmds {
        match c {
            // E122: Math template — dời caret sau phần chốt (`apply_plan_inner` dùng `cursor_left` như mã cũ).
            SessionCommand::CaretLeft { n } => caret_left = caret_left.saturating_add(*n),
            SessionCommand::DeleteBefore { chars } => delete = delete.saturating_add(*chars),
            SessionCommand::Commit { text } => {
                commit = Some(text.chars().collect());
                preedit = None; // preedit TRƯỚC commit đã được commit này thay
            }
            SessionCommand::SetPreedit { text, .. } => preedit = Some(text.chars().collect()),
            SessionCommand::RetractPreedit => preedit = Some(Vec::new()),
            SessionCommand::EatKey => out.eaten = Some(true),
            SessionCommand::ForwardKey => out.eaten = Some(false),
            SessionCommand::ModeIndicator { vi_on } => out.mode = Some(*vi_on),
            _ => {}
        }
    }
    let eaten = out.eaten.unwrap_or(false);
    let fill_caret = |plans: &mut Vec<CompositionPlan>| {
        if caret_left > 0 {
            if let Some(first) = plans.first_mut() {
                first.cursor_left = caret_left;
            }
        }
    };
    match (commit, preedit) {
        (Some(c), p) => {
            out.plans.push(plan(delete, Some(c), true, eaten));
            if let Some(p) = p {
                if !p.is_empty() {
                    // Chốt từ rồi mở composition mới trong cùng sự kiện.
                    out.plans.push(plan(0, Some(p.clone()), false, eaten));
                }
                out.preedit_after = Some(p);
            } else {
                out.preedit_after = Some(Vec::new());
            }
        }
        (None, Some(p)) => {
            if p.is_empty() {
                if composing || delete > 0 {
                    // Ẩn preedit không chốt (Esc / xoá hết từ): đóng composition rỗng.
                    out.plans.push(plan(delete, Some(Vec::new()), true, eaten));
                }
            } else {
                out.plans.push(plan(delete, Some(p.clone()), false, eaten));
            }
            out.preedit_after = Some(p);
        }
        (None, None) => {
            if delete > 0 {
                out.plans.push(plan(delete, None, false, eaten));
            }
        }
    }
    fill_caret(&mut out.plans);
    out
}

/// `AssistShow` (SF-21: câu + mục có span/kind/độ tin cậy, dựng MỘT chỗ ở `session::assist`) ⇒ `OverlayView`
/// của TSF. Kind sang mã FFI qua bảng DUY NHẤT `textvn_ffi::map_issue_kind` (Q-2: cách sửa theo kind).
pub fn overlay_view(
    sentence: &str,
    items: &[textvn_session::AssistItem],
    interactive: bool,
) -> Option<crate::assist::OverlayView> {
    let chars: Vec<char> = sentence.chars().collect();
    let issues: Vec<crate::assist::IssueView> = items
        .iter()
        .filter(|it| (it.start as usize) <= (it.end as usize) && (it.end as usize) <= chars.len())
        .take(crate::assist::MAX_OVERLAY_ISSUES)
        .map(|it| crate::assist::IssueView {
            start: it.start as usize,
            end: it.end as usize,
            message: it.text.clone(),
            suggestion: (!it.replace.is_empty()).then(|| it.replace.clone()),
            auto_fixable: it.auto_fixable,
            kind: textvn_ffi::map_issue_kind(it.kind),
            confidence: it.confidence,
        })
        .collect();
    if chars.is_empty() || issues.is_empty() {
        return None;
    }
    Some(crate::assist::OverlayView {
        sentence: chars,
        total_issues: items.len(),
        issues,
        selected: 0,
        interactive,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use textvn_session::SessionEvent;

    fn chars(s: &str) -> Vec<char> {
        s.chars().collect()
    }

    fn drive() -> Drive {
        Drive::new(Some(r#"{"config_version":1,"auto_capitalize":false}"#))
    }

    fn key(d: &mut Drive, c: char) -> Vec<SessionCommand> {
        let vk = match c {
            ' ' => 0x20,
            '.' => 0xBE,
            _ => c.to_ascii_uppercase() as u32,
        };
        d.session
            .event(SessionEvent::KeyDown {
                vk,
                ch: c as u32,
                mods: 0,
                now_ms: 1,
            })
            .into_vec()
    }

    /// E219 P/N/B: Enter ngay sau chữ đang soạn, với ĐÚNG ngữ cảnh ô TSF truyền (`KeyContext` vai BODY) và ký tự
    /// `ToUnicodeEx` trả cho Enter (`\r`): chỉ chốt chữ, không chèn ký tự xuống dòng, và phím phải tới app — nếu
    /// không, Teams/Zalo cần Enter lần hai mới gửi.
    #[test]
    fn e219_enter_sau_chu_dang_soan_phai_toi_app() {
        let run = |typed: &str, vk: u32, ch: u32| {
            let mut d = Drive::new(None);
            d.session.set_vi_on(true);
            d.session.set_key_context(textvn_session::KeyContext {
                secure: false,
                role: textvn_ffi::IME_FIELD_BODY,
                caps: textvn_ffi::IME_CAP_PREEDIT | textvn_ffi::IME_CAP_SELECTION,
                hint: -1,
                app_id: String::new(),
                imk_strategy: None,
            });
            for c in typed.chars() {
                key(&mut d, c);
            }
            let cmds = d
                .session
                .event(SessionEvent::KeyDown {
                    vk,
                    ch,
                    mods: 0,
                    now_ms: 2,
                })
                .into_vec();
            plan_from_commands(&cmds, true)
        };
        // Dương: mọi mã Enter mà OS có thể đưa; chữ có dấu, không dấu, sau một cụm.
        for ch in [0x0D, 0x0A, 0] {
            for (typed, want) in [
                ("banj", "bạn"),
                ("chaof banj", "bạn"),
                ("tooi ddi hocj", "học"),
                ("ok", "ok"),
            ] {
                let a = run(typed, 0x0D, ch);
                assert_eq!(a.eaten, Some(false), "{typed} ch={ch:#x}");
                for p in &a.plans {
                    if let Some(t) = &p.text {
                        assert_eq!(t, &chars(want), "{typed} ch={ch:#x}");
                    }
                }
            }
        }
        // Âm: Space vẫn chốt cùng dấu cách và bị ăn (CUAS) — luật cũ giữ nguyên.
        let space = run("banj", 0x20, 0x20);
        assert_eq!(space.eaten, Some(true));
        assert_eq!(space.plans[0].text, Some(chars("bạn ")));
        // Biên: chưa gõ gì / vừa cách xong ⇒ Enter đi thẳng, không đụng chữ.
        for typed in ["", "banj "] {
            let a = run(typed, 0x0D, 0x0D);
            assert_eq!(a.eaten, Some(false));
            assert!(a
                .plans
                .iter()
                .all(|p| p.text.as_deref().is_none_or(<[char]>::is_empty)));
        }
    }

    /// Gõ Telex qua session TSF: chữ ⇒ kế hoạch preedit (ăn phím); Space ⇒ chốt "việt" rồi phím cách tới
    /// app hoặc chốt cả dấu cách — kế hoạch đóng composition với đúng chữ session chốt.
    #[test]
    fn sf17a_telex_word_becomes_preedit_then_commit_plans() {
        let mut d = drive();
        let mut composing = false;
        let mut last = Applied::default();
        for c in "vieetj".chars() {
            last = plan_from_commands(&key(&mut d, c), composing);
            if let Some(p) = &last.preedit_after {
                composing = !p.is_empty();
            }
        }
        assert_eq!(last.eaten, Some(true));
        assert_eq!(last.preedit_after, Some(chars("việt")));
        let p = last.plans.last().expect("kế hoạch preedit");
        assert_eq!(p.text, Some(chars("việt")));
        assert!(!p.end);
        let sp = plan_from_commands(&key(&mut d, ' '), composing);
        let commit = sp.plans.first().expect("kế hoạch chốt");
        assert!(commit.end, "{sp:?}");
        let text: String = commit
            .text
            .clone()
            .unwrap_or_default()
            .into_iter()
            .collect();
        assert!(text.starts_with("việt"), "{sp:?}");
        assert_eq!(sp.preedit_after, Some(Vec::new()));
    }

    /// SEL-5b + E142 (G19): lỗi đã sửa qua kiểm tra vùng chọn và cặp sai→đúng người dùng chấp nhận phải
    /// tới drain của engine TRONG session (engine duy nhất lên khay). Dương: đếm + cặp có trong drain;
    /// âm: n = 0 / chuỗi rỗng không tạo drain; biên: drain xong thì sạch.
    #[test]
    fn sel5b_e142_sel_fixes_va_cap_sua_toi_drain_session() {
        let mut d = drive();
        d.note_sel_fixes(0);
        assert_eq!(d.style_drain_json(), "{}", "n = 0 không tạo drain");
        d.note_sel_fixes(2);
        d.style_note_correction("toi", "tôi");
        let json = d.style_drain_json();
        assert!(
            json.contains("\"rsi_delta\":{") && json.contains("\"sel_fixes\":2"),
            "{json}"
        );
        assert!(
            json.contains("\"from\":\"toi\"") && json.contains("\"to\":\"tôi\""),
            "E142: cặp sửa phải vào drain của session: {json}"
        );
        assert_eq!(d.style_drain_json(), "{}", "drain xong phải sạch");
    }

    /// E130 (G19): từ gõ qua session phải tới được hàng chờ lưu (drain) — trước SF-23b TSF chỉ drain engine của
    /// mã cũ nên session điều khiển học mà không lưu. Drain xong thì xoá (lần sau `"{}"`).
    #[test]
    fn e130_session_drain_ho_so_hoc_cua_engine_trong_session() {
        let mut d = drive();
        assert_eq!(
            d.style_drain_json(),
            "{}",
            "chưa gõ gì ⇒ không có gì để lưu"
        );
        for c in "vieetj nam vieetj nam ".chars() {
            let _ = key(&mut d, c);
        }
        let json = d.style_drain_json();
        assert!(
            json.contains("\"words\""),
            "từ đã gõ phải vào hàng chờ lưu: {json}"
        );
        assert_eq!(d.style_drain_json(), "{}", "drain xong phải xoá phần chờ");
    }

    /// R2-120h/E130: nhịp drain đếm chữ + Backspace; phím chord / điều hướng / modifier không đếm.
    #[test]
    fn e130_phim_dem_cho_nhip_drain() {
        assert!(counts_for_style_drain(0x41, u32::from('a'), 0));
        assert!(counts_for_style_drain(0x08, 0, 0), "Backspace");
        assert!(
            !counts_for_style_drain(0x41, u32::from('a'), textvn_ffi::MOD_CTRL),
            "Ctrl+A"
        );
        assert!(!counts_for_style_drain(0x25, 0, 0), "mũi tên trái");
        assert!(!counts_for_style_drain(0x10, 0, 0), "Shift");
    }

    // ---- E131: Ctrl+Shift / Ctrl tap — máy trạng thái DUY NHẤT trong session, đúng dạng sự kiện TSF gửi ----
    // (`observe_key_down` từ key sink + key trace ⇒ key-down modifier có thể tới 2 lần; preserved Ctrl+Shift+Space ⇒
    // `session_note_toggle_chord`; chord Ctrl+Shift+<phím> ⇒ `reset_engine` ⇒ `Reset`.)

    use textvn_session::toggle::{
        CTRL_TAP_MAX_MS, MOD_ALT, MOD_CTRL, MOD_SHIFT, TOGGLE_DEBOUNCE_MS, VK_CONTROL, VK_MENU,
        VK_SHIFT, VK_SPACE,
    };
    use textvn_session::{ResetKind, ToggleOutcome};

    fn down(d: &mut Drive, vk: u32, mods: u32, t: u64) -> Vec<SessionCommand> {
        d.session
            .event(SessionEvent::KeyDown {
                vk,
                ch: 0,
                mods,
                now_ms: t,
            })
            .into_vec()
    }

    fn up(d: &mut Drive, vk: u32, mods: u32, t: u64) -> Vec<SessionCommand> {
        d.session
            .event(SessionEvent::KeyUp {
                vk,
                mods,
                now_ms: t,
            })
            .into_vec()
    }

    fn toggles(cmds: &[SessionCommand]) -> usize {
        cmds.iter()
            .filter(|c| matches!(c, SessionCommand::ModeIndicator { .. }))
            .count()
    }

    /// Ctrl+Shift nhấn rồi nhả ở `t` (key-down đã tới `dup` lần mỗi phím — key sink + key trace + auto-repeat).
    fn ctrl_shift(d: &mut Drive, t: u64, dup: usize) -> usize {
        for _ in 0..dup {
            let _ = down(d, VK_CONTROL, MOD_CTRL, t);
        }
        for _ in 0..dup {
            let _ = down(d, VK_SHIFT, MOD_CTRL | MOD_SHIFT, t);
        }
        let n = toggles(&up(d, VK_SHIFT, MOD_CTRL, t));
        n + toggles(&up(d, VK_CONTROL, 0, t))
    }

    #[test]
    fn e131_duong_dung_ctrl_shift_chuyen_che_do_dung_mot_lan() {
        let mut d = drive();
        let vi = d.session.vi_on();
        assert_eq!(
            ctrl_shift(&mut d, 1_000, 1),
            1,
            "Ctrl+Shift nhả ⇒ chuyển đúng 1 lần"
        );
        assert_eq!(d.session.vi_on(), !vi);
        assert_eq!(ctrl_shift(&mut d, 5_000, 1), 1);
        assert_eq!(d.session.vi_on(), vi, "lần hai chuyển về");
    }

    #[test]
    fn e131_key_down_trung_tu_hai_sink_va_auto_repeat_khong_nhan_doi() {
        let mut d = drive();
        let vi = d.session.vi_on();
        assert_eq!(
            ctrl_shift(&mut d, 1_000, 2),
            1,
            "key sink + key trace ⇒ vẫn 1 lần"
        );
        assert_eq!(
            ctrl_shift(&mut d, 5_000, 30),
            1,
            "giữ lâu (auto-repeat 30 lần) ⇒ vẫn 1 lần"
        );
        assert_eq!(d.session.vi_on(), vi);
    }

    #[test]
    fn e131_chi_key_trace_thay_shift_van_chuyen() {
        // R17: Windows nuốt Shift trước key sink ⇒ chỉ MỘT key-down Shift (từ key trace) — phải đủ để arm.
        let mut d = drive();
        let _ = down(&mut d, VK_CONTROL, MOD_CTRL, 100);
        let _ = down(&mut d, VK_SHIFT, MOD_CTRL | MOD_SHIFT, 110);
        assert_eq!(
            toggles(&up(&mut d, VK_CONTROL, MOD_SHIFT, 150)),
            1,
            "nhả Ctrl trước cũng chuyển"
        );
        assert_eq!(
            toggles(&up(&mut d, VK_SHIFT, 0, 160)),
            0,
            "nhả phím còn lại không chuyển lần hai"
        );
    }

    #[test]
    fn e131_am_chord_ctrl_shift_phim_khac_khong_chuyen() {
        let mut d = drive();
        let vi = d.session.vi_on();
        let _ = down(&mut d, VK_CONTROL, MOD_CTRL, 100);
        let _ = down(&mut d, VK_SHIFT, MOD_CTRL | MOD_SHIFT, 110);
        // Ctrl+Shift+A: nhánh chord của TSF ⇒ `reset_engine` ⇒ Reset.
        let _ = d.session.event(SessionEvent::Reset {
            kind: ResetKind::App,
            now_ms: 0,
        });
        assert_eq!(toggles(&up(&mut d, VK_SHIFT, MOD_CTRL, 150)), 0);
        assert_eq!(toggles(&up(&mut d, VK_CONTROL, 0, 160)), 0);
        assert_eq!(d.session.vi_on(), vi);
        // Có Alt ⇒ không arm (Ctrl+Alt+Shift là phím tắt khác).
        let _ = down(&mut d, VK_CONTROL, MOD_CTRL, 1_000);
        let _ = down(&mut d, VK_MENU, MOD_CTRL | MOD_ALT, 1_005);
        let _ = down(&mut d, VK_SHIFT, MOD_CTRL | MOD_ALT | MOD_SHIFT, 1_010);
        assert_eq!(toggles(&up(&mut d, VK_SHIFT, MOD_CTRL | MOD_ALT, 1_050)), 0);
        assert_eq!(d.session.vi_on(), vi);
    }

    #[test]
    fn e131_preserved_ctrl_shift_space_khong_chuyen_lan_hai_khi_nha() {
        let mut d = drive();
        let _ = down(&mut d, VK_CONTROL, MOD_CTRL, 100);
        let _ = down(&mut d, VK_SHIFT, MOD_CTRL | MOD_SHIFT, 110);
        // `session_note_toggle_chord`: preserved key đã chuyển chế độ (qua khay) — session nhận cùng hợp âm.
        let _ = d.session.event(SessionEvent::KeyDown {
            vk: VK_SPACE,
            ch: VK_SPACE,
            mods: MOD_CTRL | MOD_SHIFT,
            now_ms: 120,
        });
        assert_eq!(
            toggles(&up(&mut d, VK_SHIFT, MOD_CTRL, 400)),
            0,
            "nhả Shift sau hợp âm: KHÔNG chuyển lần hai"
        );
        assert_eq!(toggles(&up(&mut d, VK_CONTROL, 0, 410)), 0);
    }

    #[test]
    fn e131_bien_debounce_phim_chuyen() {
        let mut d = drive();
        let t0 = 10_000;
        assert_eq!(ctrl_shift(&mut d, t0, 1), 1);
        assert_eq!(
            ctrl_shift(&mut d, t0 + TOGGLE_DEBOUNCE_MS - 1, 1),
            0,
            "trong cửa sổ debounce ⇒ bỏ"
        );
        assert_eq!(
            ctrl_shift(&mut d, t0 + TOGGLE_DEBOUNCE_MS, 1),
            1,
            "đúng biên debounce ⇒ chuyển"
        );
    }

    #[test]
    fn e131_bien_ctrl_tap() {
        let mut d = drive();
        let _ = down(&mut d, VK_CONTROL, MOD_CTRL, 1_000);
        let _ = up(&mut d, VK_CONTROL, 0, 1_000 + CTRL_TAP_MAX_MS);
        assert_eq!(
            d.session.last_toggle_outcome(),
            ToggleOutcome::CtrlTap,
            "đúng biên 400 ms ⇒ Ctrl tap"
        );
        let _ = down(&mut d, VK_CONTROL, MOD_CTRL, 5_000);
        let _ = up(&mut d, VK_CONTROL, 0, 5_000 + CTRL_TAP_MAX_MS + 1);
        assert_eq!(
            d.session.last_toggle_outcome(),
            ToggleOutcome::None,
            "giữ quá 400 ms ⇒ không phải tap"
        );
        // Ctrl tap không bao giờ đổi chế độ.
        let vi = d.session.vi_on();
        let _ = down(&mut d, VK_CONTROL, MOD_CTRL, 9_000);
        assert_eq!(toggles(&up(&mut d, VK_CONTROL, 0, 9_010)), 0);
        assert_eq!(d.session.vi_on(), vi);
    }

    // ---- E130: nhịp + nội dung drain hồ sơ học (G19, G8) ----

    #[test]
    fn e130_ma_tran_phim_dem_drain() {
        use textvn_ffi::{MOD_ALT, MOD_CAPS, MOD_CTRL, MOD_SHIFT, MOD_SUPER};
        // Dương: chữ thường/hoa (Shift, Caps Lock), số, dấu câu, Space, Backspace.
        for (vk, ch, mods) in [
            (0x41, 'a' as u32, 0),
            (0x41, 'A' as u32, MOD_SHIFT),
            (0x41, 'A' as u32, MOD_CAPS),
            (0x31, '1' as u32, 0),
            (0xBE, '.' as u32, 0),
            (0x20, ' ' as u32, 0),
            (0x08, 0, 0),
            (0x08, 0, MOD_SHIFT),
        ] {
            assert!(
                counts_for_style_drain(vk, ch, mods),
                "phải đếm: vk={vk:#x} mods={mods:#x}"
            );
        }
        // Âm: chord Ctrl/Alt/Win, AltGr (Ctrl+Alt), Ctrl+Space, Ctrl+Backspace, điều hướng, Delete, Enter, Tab, Esc,
        // modifier đứng một mình, phím không có ký tự.
        for (vk, ch, mods) in [
            (0x41, 'a' as u32, MOD_CTRL),
            (0x41, 'a' as u32, MOD_ALT),
            (0x41, 'a' as u32, MOD_SUPER),
            (0x51, '@' as u32, MOD_CTRL | MOD_ALT),
            (0x20, ' ' as u32, MOD_CTRL),
            (0x08, 0, MOD_CTRL),
            (0x25, 0, 0),
            (0x2E, 0, 0),
            (0x0D, '\r' as u32, 0),
            (0x09, '\t' as u32, 0),
            (0x1B, 0x1B, 0),
            (0x10, 0, MOD_SHIFT),
            (0x11, 0, MOD_CTRL),
            (0x70, 0, 0),
        ] {
            assert!(
                !counts_for_style_drain(vk, ch, mods),
                "không được đếm: vk={vk:#x} mods={mods:#x}"
            );
        }
    }

    #[test]
    fn e130_tat_hoc_thi_khong_luu_chu_chi_con_bo_dem_rsi() {
        let mut d = Drive::new(Some(
            r#"{"config_version":1,"auto_capitalize":false,"style_profile":{"enabled":false,"decided":true}}"#,
        ));
        for c in "vieetj nam vieetj nam ".chars() {
            let _ = key(&mut d, c);
        }
        let json = d.style_drain_json();
        // Người dùng tắt Tự học ⇒ KHÔNG chữ nào được lưu; chỉ còn bộ đếm Dream RSI (G19 — đếm phím, không nội dung, G8).
        assert!(
            json.contains("\"words\":[]") && json.contains("\"corrections\":[]"),
            "{json}"
        );
        assert!(
            !json.contains("vi\u{1ec7}t") && !json.contains("nam\""),
            "{json}"
        );
        assert!(
            json.contains("\"keys_typed\":22"),
            "bộ đếm RSI vẫn tăng đúng số phím chữ: {json}"
        );
    }

    #[test]
    fn e130_o_mat_khau_khong_hoc_g8() {
        let mut d = drive();
        let _ = d.session.set_key_context(textvn_session::KeyContext {
            secure: true,
            role: textvn_ffi::IME_FIELD_BODY,
            caps: textvn_ffi::IME_CAP_PREEDIT | textvn_ffi::IME_CAP_SELECTION,
            hint: -1,
            app_id: String::new(),
            imk_strategy: None,
        });
        for c in "matkhau bimat matkhau bimat ".chars() {
            let _ = key(&mut d, c);
        }
        let json = d.style_drain_json();
        assert!(
            !json.contains("matkhau") && !json.contains("bimat"),
            "ô mật khẩu (S3/G8) không được học chữ gõ: {json}"
        );
    }

    #[test]
    fn e130_drain_sau_cau_hoc_lai_tu_dau() {
        let mut d = drive();
        for c in "vieetj nam ".chars() {
            let _ = key(&mut d, c);
        }
        let first = d.style_drain_json();
        assert!(first.contains("\"words\""), "{first}");
        assert_eq!(
            d.style_drain_json(),
            "{}",
            "drain hai lần liền ⇒ lần hai rỗng (không gửi trùng)"
        );
        for c in "hoaf binhf ".chars() {
            let _ = key(&mut d, c);
        }
        let second = d.style_drain_json();
        assert!(second.contains("\"words\""), "học tiếp sau drain: {second}");
    }

    /// E106: thời gian dừng gõ của Trợ lý trên TSF = mặc định CHUNG của config/UI (không hằng riêng adapter) — phím
    /// gõ qua session hẹn `TIMER_IDLE` đúng `ASSIST_IDLE_MS_DEFAULT` khi config không đặt, đúng giá trị khi đặt.
    #[test]
    fn e106_idle_default_matches_config_and_ui() {
        use textvn_session::assist::TIMER_IDLE;
        assert_eq!(
            textvn_config::Config::default().assist.display.idle_ms,
            textvn_config::ASSIST_IDLE_MS_DEFAULT
        );
        let armed = |cfg: &str| -> Vec<u32> {
            let mut d = Drive::new(Some(cfg));
            "tooi tooi ddi "
                .chars()
                .flat_map(|c| key(&mut d, c))
                .filter_map(|c| match c {
                    SessionCommand::TimerStart { id, ms } if id == TIMER_IDLE => Some(ms),
                    _ => None,
                })
                .collect()
        };
        let default_ms =
            armed(r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"highlight"}}"#);
        assert!(!default_ms.is_empty(), "phím gõ phải hẹn timer dừng gõ");
        assert!(
            default_ms
                .iter()
                .all(|&m| m == textvn_config::ASSIST_IDLE_MS_DEFAULT),
            "{default_ms:?}"
        );
        let custom = armed(
            r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"highlight","display":{"idle_ms":300}}}"#,
        );
        assert!(
            !custom.is_empty() && custom.iter().all(|&m| m == 300),
            "{custom:?}"
        );
        let off = armed(r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"off"}}"#);
        assert!(off.is_empty(), "Trợ lý tắt ⇒ không hẹn timer: {off:?}");
    }

    #[test]
    fn sf17a_plan_shapes() {
        // Xoá trước + chốt (bản sửa Trợ lý ngoài composition).
        let a = plan_from_commands(
            &[
                SessionCommand::DeleteBefore { chars: 3 },
                SessionCommand::Commit { text: "abc".into() },
                SessionCommand::EatKey,
            ],
            false,
        );
        assert_eq!(a.plans.len(), 1);
        assert_eq!(a.plans[0].delete_before, 3);
        assert_eq!(a.plans[0].text, Some(chars("abc")));
        assert!(a.plans[0].end && a.plans[0].eaten);
        // Chốt rồi mở preedit mới trong cùng sự kiện ⇒ 2 kế hoạch theo thứ tự.
        let b = plan_from_commands(
            &[
                SessionCommand::Commit { text: "x".into() },
                SessionCommand::SetPreedit {
                    text: "y".into(),
                    cursor: 1,
                },
                SessionCommand::EatKey,
            ],
            true,
        );
        assert_eq!(b.plans.len(), 2);
        assert!(b.plans[0].end && !b.plans[1].end);
        assert_eq!(b.preedit_after, Some(chars("y")));
        // Ẩn preedit khi đang soạn ⇒ đóng composition rỗng; khi không soạn ⇒ không làm gì.
        let c = plan_from_commands(
            &[
                SessionCommand::SetPreedit {
                    text: String::new(),
                    cursor: 0,
                },
                SessionCommand::ForwardKey,
            ],
            true,
        );
        assert_eq!(c.plans.len(), 1);
        assert_eq!(c.plans[0].text, Some(Vec::new()));
        assert_eq!(c.eaten, Some(false));
        let d = plan_from_commands(&[SessionCommand::ForwardKey], false);
        assert!(d.plans.is_empty());
        // Chế độ.
        let e = plan_from_commands(
            &[
                SessionCommand::ModeIndicator { vi_on: false },
                SessionCommand::EatKey,
            ],
            false,
        );
        assert_eq!(e.mode, Some(false));
    }

    /// SF-17b-2: mục `AssistShow` (SF-21) ⇒ `OverlayView` TSF — span ngoài câu bị bỏ (fail-safe), kind qua
    /// bảng duy nhất `textvn_ffi::map_issue_kind`, gợi ý rỗng = không gợi ý, tối đa `MAX_OVERLAY_ISSUES`.
    #[test]
    fn sf17b2_overlay_view_from_session_items() {
        use textvn_assist::IssueKind;
        use textvn_session::AssistItem;
        let item = |start: u32, end: u32, replace: &str, kind: IssueKind| AssistItem {
            text: "msg".into(),
            replace: replace.into(),
            start,
            end,
            kind,
            auto_fixable: true,
            confidence: 90,
        };
        let v = overlay_view(
            "tôi tôi đi",
            &[
                item(0, 4, "", IssueKind::DuplicateWord),
                item(99, 120, "x", IssueKind::DuplicateWord),
            ],
            true,
        )
        .expect("view");
        assert_eq!(v.issues.len(), 1, "span ngoài câu bị bỏ");
        assert_eq!(v.total_issues, 2);
        assert_eq!(v.issues[0].suggestion, None);
        assert_eq!(
            v.issues[0].kind,
            textvn_ffi::map_issue_kind(IssueKind::DuplicateWord)
        );
        assert!(v.interactive);
        assert!(overlay_view("", &[item(0, 0, "", IssueKind::DuplicateWord)], false).is_none());
    }

    /// E176 P/N/B: chỉ đọc `GetText(256)` trên Ctrl+Z, Ctrl+Space, hoặc dấu câu ranh giới khi Mode 2 bật.
    #[test]
    fn e176_should_feed_surrounding_on_key_pnb() {
        use textvn_ffi::{MOD_CAPS, MOD_CTRL, MOD_SHIFT};
        // Dương: Ctrl+Z (kể cả khi Mode 2 tắt), Ctrl+Space (kể cả khi Mode 2 tắt), dấu câu/space khi Mode 2 bật.
        assert!(should_feed_surrounding_on_key(
            b'Z' as u32,
            0,
            MOD_CTRL,
            false
        ));
        assert!(should_feed_surrounding_on_key(
            b'Z' as u32,
            0,
            MOD_CTRL | MOD_CAPS,
            false
        ));
        assert!(should_feed_surrounding_on_key(0x20, 0x20, MOD_CTRL, false));
        for ch in [' ', '.', ',', '!', '?', ';', ':'] {
            let vk = if ch == ' ' { 0x20 } else { 0xBE };
            assert!(
                should_feed_surrounding_on_key(vk, ch as u32, 0, true),
                "ch={ch:?}"
            );
        }

        // Âm: chữ cái/chữ số/Backspace/Enter/Tab/Escape không đọc kể cả Mode 2 bật; dấu câu không đọc khi Mode 2 tắt.
        for ch in ['a', 's', 'f', '0', '9'] {
            assert!(!should_feed_surrounding_on_key(
                ch.to_ascii_uppercase() as u32,
                ch as u32,
                0,
                true
            ));
        }
        for vk in [0x08u32, 0x0D, 0x09, 0x1B, 0x25, 0x26] {
            assert!(
                !should_feed_surrounding_on_key(vk, 0, 0, true),
                "vk={vk:#x}"
            );
        }
        assert!(!should_feed_surrounding_on_key(0x20, b' ' as u32, 0, false));
        assert!(!should_feed_surrounding_on_key(0xBE, b'.' as u32, 0, false));

        // Biên: Ctrl+Shift+Z không phải Undo; ch == 0 trên VK ký tự thường -> false.
        assert!(!should_feed_surrounding_on_key(
            b'Z' as u32,
            0,
            MOD_CTRL | MOD_SHIFT,
            false
        ));
        assert!(!should_feed_surrounding_on_key(b'A' as u32, 0, 0, true));
    }
}
