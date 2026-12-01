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
}

impl Drive {
    /// Session có engine, chính sách TSF, cài đặt Trợ lý theo config.
    pub fn new(config_json: Option<&str>) -> Self {
        let cfg = config_json
            .and_then(|j| textvn_config::parse_config(j).ok())
            .unwrap_or_default();
        // E124: engine + Trợ lý từ MỘT config (`Session::with_config`).
        let session = Session::with_config(Caps::none(), ComposePolicy::TSF, cfg);
        Self { session }
    }

    /// Config đổi (tray/IPC) ⇒ nạp lại engine + Trợ lý; config hỏng ⇒ giữ cũ (P0-3 §1.3).
    pub fn reload_config(&mut self, config_json: &str) {
        if let Ok(cfg) = textvn_config::parse_config(config_json) {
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
}
