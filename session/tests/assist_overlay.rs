// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-21: `AssistShow` mang đủ dữ liệu để overlay TSF (SF-17b-2) vẽ câu + tô sáng từng lỗi mà KHÔNG dựng lại span
//! ở adapter (G22): `sentence` + mỗi mục `start/end` (ký tự trong `sentence`), `kind` (có kiểu — Q-2), `auto_fixable`,
//! `confidence`. Mục dựng MỘT chỗ từ đúng tập lỗi đã lọc ⇒ chỉ số `Select` khớp thứ tự mục. Chạy cả bảng dừng gõ
//! (idle) lẫn Ctrl+Space theo yêu cầu, session Linux và IMK. G8: chỉ câu corpus cố định.

use textvn_assist::IssueKind;
use textvn_session::assist::TIMER_IDLE;
use textvn_session::compose::ComposePolicy;
use textvn_session::engine_opts::options_from_config;
use textvn_session::imk::ImkStrategy;
use textvn_session::{AssistAction, AssistItem, Caps, Session, SessionCommand, SessionEvent};

const CFG: &str = r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"highlight"}}"#;
const TYPED: &str = "tooi tooi ddi hojc ";
const DOC: &str = "tôi tôi đi học ";

fn session(imk: bool) -> Session {
    let cfg = textvn_config::parse_config(CFG).expect("config hợp lệ");
    let opts = options_from_config(cfg.clone());
    let mut s = if imk {
        Session::with_engine_imk(Caps::none(), opts, ImkStrategy::Preedit)
    } else {
        Session::with_engine(Caps::none(), ComposePolicy::LINUX, opts)
    };
    s.host_mut()
        .expect("session có engine")
        .set_assist_settings(cfg.assist.clone());
    s
}

fn typed(s: &mut Session) {
    for (i, c) in TYPED.chars().enumerate() {
        let vk = if c == ' ' {
            0x20
        } else {
            c.to_ascii_uppercase() as u32
        };
        let _ = s.event(SessionEvent::KeyDown {
            vk,
            ch: c as u32,
            mods: 0,
            now_ms: 10 + i as u64 * 40,
        });
    }
}

fn show(cmds: &[SessionCommand]) -> Option<(Vec<AssistItem>, String)> {
    cmds.iter().find_map(|c| match c {
        SessionCommand::AssistShow { items, sentence } => Some((items.clone(), sentence.clone())),
        _ => None,
    })
}

fn idle(s: &mut Session) -> Vec<SessionCommand> {
    s.event(SessionEvent::Timer {
        id: TIMER_IDLE,
        now_ms: 3_000,
    })
    .into_vec()
}

fn on_demand(s: &mut Session) -> Vec<SessionCommand> {
    s.event(SessionEvent::KeyDown {
        vk: 0x20,
        ch: ' ' as u32,
        mods: 0x2,
        now_ms: 3_000,
    })
    .into_vec()
}

/// Mọi mục: span hợp lệ trong `sentence`; có lỗi lặp từ với span phủ đúng "tôi" lặp; trường khớp lỗi engine.
fn check_items(label: &str, items: &[AssistItem], sentence: &str) -> usize {
    let chars: Vec<char> = sentence.chars().collect();
    assert!(!items.is_empty(), "{label}");
    assert!(
        sentence.ends_with("học "),
        "{label}: câu đã kiểm {sentence:?}"
    );
    for it in items {
        let (a, b) = (it.start as usize, it.end as usize);
        assert!(
            a < b && b <= chars.len(),
            "{label}: span {a}..{b} ngoài câu {sentence:?}"
        );
        assert!(it.confidence <= 100, "{label}");
    }
    let dup = items
        .iter()
        .position(|it| it.kind == IssueKind::DuplicateWord)
        .unwrap_or_else(|| panic!("{label}: thiếu mục lặp từ: {items:?}"));
    let it = &items[dup];
    let span: String = chars[it.start as usize..it.end as usize].iter().collect();
    assert_eq!(
        span.trim(),
        "tôi",
        "{label}: span lặp từ phải là chữ lặp: {span:?}"
    );
    assert!(it.auto_fixable, "{label}: lặp từ là lỗi objective");
    dup
}

#[test]
fn sf21_bang_mang_cau_span_kind_va_chi_so_khop_select() {
    for imk in [false, true] {
        for path in ["idle", "on-demand"] {
            let label = format!("imk={imk} {path}");
            let mut s = session(imk);
            typed(&mut s);
            let c = if path == "idle" {
                idle(&mut s)
            } else {
                on_demand(&mut s)
            };
            let (items, sentence) =
                show(&c).unwrap_or_else(|| panic!("{label}: bảng phải hiện: {c:?}"));
            let dup = check_items(&label, &items, &sentence);
            // Chỉ số mục = chỉ số Select: chọn mục lặp từ ⇒ bản sửa bỏ đúng chữ lặp.
            let _ = s.event(SessionEvent::Surrounding { before: DOC });
            let sel = s
                .event(SessionEvent::AssistAction {
                    action: AssistAction::Select { index: dup as u16 },
                    now_ms: 3_500,
                })
                .into_vec();
            assert!(
                sel.iter().any(
                    |x| matches!(x, SessionCommand::Commit { text } if !text.contains("tôi tôi"))
                ),
                "{label}: chọn mục #{dup} phải sửa lặp từ: {sel:?}"
            );
        }
    }
}

#[test]
fn sf21_muc_chi_bao_khong_co_goi_y() {
    // Mục chỉ báo (không có gợi ý) ⇒ `replace` rỗng (TSF: `suggestion = None`).
    let item = textvn_session::assist::item_from_issue(&textvn_assist::Issue {
        kind: IssueKind::DoubleNegative,
        span: textvn_assist::Span { start: 2, end: 9 },
        message: "Phủ định kép".into(),
        suggestions: vec![],
        auto_fixable: false,
        confidence: 70,
        fix: None,
    });
    assert_eq!((item.start, item.end), (2, 9));
    assert!(item.replace.is_empty());
    assert_eq!(item.kind, IssueKind::DoubleNegative);
    assert!(!item.auto_fixable);
    assert_eq!(item.confidence, 70);
}
