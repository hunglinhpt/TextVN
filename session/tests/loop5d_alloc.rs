// SPDX-License-Identifier: GPL-3.0-or-later
//! LOOP-5d — số cấp phát heap của lớp `textvn-session` trên đường phím (P0-8 §7). Engine đã 0 cấp phát (LOOP-5/5b/5c);
//! phần còn lại là `Session::event_into` + pool chuỗi của `Commands` + `Composer::key_meta`.
//! (Kế thừa khung đo của `claude-opus-7e41b2d9` trong `D:/AppAI/TextVN-loop5d`.)

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use textvn_session::compose::{
    plan_key_into, plan_key_with, BoundaryPolicy, ComposePolicy, Composer, EngineStep, KeyKind,
};
use textvn_session::{Caps, Commands, ResetKind, Session, SessionEvent, TimerId};

struct CountingAlloc;

thread_local! {
    static ALLOC_ACTIVE: Cell<bool> = const { Cell::new(false) };
    static ALLOC_COUNT: Cell<usize> = const { Cell::new(0) };
    /// Chẩn đoán: ghi khung `textvn_*` đầu tiên của mỗi cấp phát.
    static SITE_MODE: Cell<bool> = const { Cell::new(false) };
    static IN_PROBE: Cell<bool> = const { Cell::new(false) };
    static SITES: RefCell<HashMap<String, usize>> = RefCell::new(HashMap::new());
}

fn note_alloc() {
    if !ALLOC_ACTIVE.try_with(Cell::get).unwrap_or(false) {
        return;
    }
    let _ = ALLOC_COUNT.try_with(|n| n.set(n.get().saturating_add(1)));
    if SITE_MODE.try_with(Cell::get).unwrap_or(false)
        && !IN_PROBE.try_with(Cell::get).unwrap_or(true)
    {
        IN_PROBE.with(|p| p.set(true));
        let bt = std::backtrace::Backtrace::force_capture().to_string();
        let site = bt
            .lines()
            .map(str::trim)
            .find(|l| {
                (l.contains("textvn_session::") || l.contains("textvn_core::"))
                    && !l.contains("loop5d_alloc")
            })
            .unwrap_or("?")
            .to_string();
        SITES.with(|m| *m.borrow_mut().entry(site).or_insert(0) += 1);
        IN_PROBE.with(|p| p.set(false));
    }
}

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note_alloc();
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note_alloc();
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL_ALLOC: CountingAlloc = CountingAlloc;

struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        ALLOC_ACTIVE.with(|c| c.set(false));
    }
}

fn measure<R>(f: impl FnOnce() -> R) -> (R, usize) {
    ALLOC_ACTIVE.with(|c| c.set(false));
    ALLOC_COUNT.with(|n| n.set(0));
    let guard = Guard;
    ALLOC_ACTIVE.with(|c| c.set(true));
    let r = f();
    drop(guard);
    (r, ALLOC_COUNT.with(Cell::get))
}

/// Câu Telex 60 phím (như số đo LOOP-5c).
const SENTENCE: &str = "hoom nay tooi ddi hojc vaf vieets baif tieengs vieetj nhanh ";

fn vk_of(c: char) -> u32 {
    match c {
        ' ' => 0x20,
        _ => c.to_ascii_uppercase() as u32,
    }
}

fn session(policy: ComposePolicy) -> Session {
    let cfg =
        textvn_config::parse_config(r#"{"config_version":1,"auto_capitalize":false}"#).unwrap();
    Session::with_config(Caps::none(), policy, cfg)
}

/// Gõ câu bằng `Session::event` (API trả `Commands` mới mỗi sự kiện) — đếm cấp phát cho cả câu.
fn type_with_event(s: &mut Session, now: &mut u64) -> usize {
    let mut total = 0;
    for c in SENTENCE.chars() {
        *now += 50;
        let t = *now;
        let ((), n) = measure(|| {
            drop(s.event(SessionEvent::KeyDown {
                vk: vk_of(c),
                ch: c as u32,
                mods: 0,
                now_ms: t,
            }));
            drop(s.event(SessionEvent::KeyUp {
                vk: vk_of(c),
                mods: 0,
                now_ms: t + 10,
            }));
        });
        total += n;
    }
    total
}

/// Gõ câu bằng `Session::event_into` (tái dùng `Commands` + pool chuỗi) — đếm cấp phát cho cả câu.
fn type_with_event_into(s: &mut Session, cmds: &mut Commands, now: &mut u64, text: &str) -> usize {
    let mut total = 0;
    for c in text.chars() {
        *now += 50;
        let t = *now;
        let ((), n) = measure(|| {
            s.event_into(
                SessionEvent::KeyDown {
                    vk: vk_of(c),
                    ch: c as u32,
                    mods: 0,
                    now_ms: t,
                },
                cmds,
            );
            s.event_into(
                SessionEvent::KeyUp {
                    vk: vk_of(c),
                    mods: 0,
                    now_ms: t + 10,
                },
                cmds,
            );
        });
        total += n;
    }
    total
}

#[test]
fn loop5d_so_do_hien_tai() {
    for (name, policy) in [("linux", ComposePolicy::LINUX), ("tsf", ComposePolicy::TSF)] {
        let mut s = session(policy);
        let mut now = 1_000;
        let warm = type_with_event(&mut s, &mut now);
        let steady = type_with_event(&mut s, &mut now);
        eprintln!("LOOP-5d event() {name}: warm={warm} steady={steady} (60 phím, xuống + lên)");
    }
}

fn session_with_cfg(policy: ComposePolicy, json: &str, doc_model: bool) -> Session {
    let cfg = textvn_config::parse_config(json).unwrap();
    let mut s = Session::with_config(
        Caps {
            preedit: true,
            surrounding_text: true,
            delete_surrounding: true,
            inline_ghost: policy == ComposePolicy::TSF,
            key_up_events: true,
            forward_key: policy == ComposePolicy::LINUX,
        },
        policy,
        cfg,
    );
    s.set_doc_model(doc_model);
    s
}

/// Cổng cứng LOOP-5d (P0-8 §7): `event_into` đạt đúng 0 cấp phát heap ở trạng thái ổn định
/// trên CẢ 2 chính sách Linux & TSF — bao gồm Telex, Backspace, khôi phục tiếng Anh, VNI,
/// gợi ý chữ mờ (`suggest_vn_complete`) và mô hình `DocModel`.
#[test]
fn loop5d_linux_and_tsf_steady_zero_allocs() {
    let corpus = concat!(
        "hoom nay tooi ddi hojc vaf vieets baif tieengs vieetj nhanh, ",
        "gox file test vaf usser, tieengs\u{8}\u{8}s vieejt xoas\u{8} ddi. "
    );
    let cfg_default = r#"{"config_version":1,"auto_capitalize":false}"#;
    let cfg_vni = r#"{"config_version":1,"auto_capitalize":false,"method":"vni"}"#;

    for (name, policy, json, doc_model, text) in [
        (
            "linux-telex-doc-ghost",
            ComposePolicy::LINUX,
            cfg_default,
            true,
            corpus,
        ),
        (
            "tsf-telex-ghost",
            ComposePolicy::TSF,
            cfg_default,
            false,
            corpus,
        ),
        (
            "linux-vni",
            ComposePolicy::LINUX,
            cfg_vni,
            true,
            "to6i d9i ho5c tie6ng1 vie65t va2 usser ",
        ),
        (
            "tsf-vni",
            ComposePolicy::TSF,
            cfg_vni,
            false,
            "to6i d9i ho5c tie6ng1 vie65t va2 usser ",
        ),
    ] {
        let mut s = session_with_cfg(policy, json, doc_model);
        let mut cmds = Commands::new();
        let mut now = 1_000;
        for _ in 0..4 {
            let _ = type_with_event_into(&mut s, &mut cmds, &mut now, text);
        }
        let steady = type_with_event_into(&mut s, &mut cmds, &mut now, text);
        assert_eq!(
            steady, 0,
            "LOOP-5d {name}: mong đợi 0 allocs ổn định, đo được {steady}"
        );
    }
}

/// QA-PNB (cạnh tích cực, âm, biên): `event_into` tái dùng buffer cho ĐÚNG cùng chuỗi lệnh
/// như `event`, đồng thời giữ giới hạn pool của `Commands::clear` (tối đa 8 chuỗi, capacity ≤ 1024).
#[test]
fn loop5d_event_into_parity_and_pool_bounds() {
    let cfg = r#"{"config_version":1,"auto_capitalize":false}"#;
    for policy in [ComposePolicy::LINUX, ComposePolicy::TSF] {
        let mut s_ref = session_with_cfg(policy, cfg, true);
        let mut s_into = session_with_cfg(policy, cfg, true);
        let mut cmds = Commands::new();
        let mut now = 2_000;

        // 1. Gõ Telex + Backspace + Space + Esc + Enter + Unicode ngoài BMP (emoji) + ô secure + toggle.
        let mut events: Vec<SessionEvent<'static>> = Vec::new();
        for c in "vieetj\u{8}j nha\x1btooi ".chars() {
            now += 40;
            events.push(SessionEvent::KeyDown {
                vk: vk_of(c),
                ch: c as u32,
                mods: 0,
                now_ms: now,
            });
            events.push(SessionEvent::KeyUp {
                vk: vk_of(c),
                mods: 0,
                now_ms: now + 10,
            });
        }
        events.push(SessionEvent::Surrounding { before: "tôi " });
        events.push(SessionEvent::KeyDown {
            vk: textvn_core::keymap::vk::SPACE,
            ch: ' ' as u32,
            mods: textvn_core::keymap::MOD_CTRL,
            now_ms: now + 60,
        });
        events.push(SessionEvent::KeyDown {
            vk: textvn_core::keymap::vk::RETURN,
            ch: '\r' as u32,
            mods: 0,
            now_ms: now + 100,
        });
        // Emoji ngoài BMP (4-byte UTF-8, 2 code unit UTF-16).
        events.push(SessionEvent::KeyDown {
            vk: 0,
            ch: '🚀' as u32,
            mods: 0,
            now_ms: now + 140,
        });
        events.push(SessionEvent::Reset {
            kind: ResetKind::App,
            now_ms: now + 180,
        });
        events.push(SessionEvent::FocusIn {
            app_id: "pwd",
            field_role: 0,
            secure: true,
            terminal: false,
            now_ms: now + 200,
        });
        events.push(SessionEvent::KeyDown {
            vk: 0x41,
            ch: 'a' as u32,
            mods: 0,
            now_ms: now + 220,
        });
        events.push(SessionEvent::FocusIn {
            app_id: "notes",
            field_role: 0,
            secure: false,
            terminal: false,
            now_ms: now + 200,
        });
        events.push(SessionEvent::Timer {
            id: TimerId(99),
            now_ms: now + 260,
        });
        events.push(SessionEvent::FocusOut);

        for ev in events {
            let expected = s_ref.event(ev.clone());
            s_into.event_into(ev, &mut cmds);
            assert_eq!(cmds.as_slice(), expected.as_slice());
            assert_eq!(s_into.doc_known(), s_ref.doc_known());
        }
    }

    // 2. Biên pool chuỗi: chuỗi > 1024 byte không giữ lại vô hạn; tái dùng vẫn cho commit đúng.
    let mut c = Commands::new();
    let big = "a".repeat(2048);
    c.push_commit_str(&big);
    c.clear();
    c.push_commit_str("ngắn");
    assert_eq!(c.committed_text(), Some("ngắn"));
    // Đưa > 8 preedit/commit vào pool rồi clear không panic và không mất dữ liệu lần sau.
    let mut composer = Composer::new(ComposePolicy::LINUX);
    let mut step = EngineStep::pass();
    step.action = textvn_core::ACTION_REPLACE;
    step.insert = vec!['v', 'i', 'ệ', 't'];
    for _ in 0..12 {
        c.clear();
        let _ = composer.key_meta(KeyKind::Char('j'), &step, true, &mut c);
    }
    assert_eq!(c.committed_text(), None);
}

/// QA-PNB: `plan_key_into` khớp 100% `plan_key_with` trên mọi `Action`, ranh giới Linux/TSF,
/// `max_len` (256), `consumed`, `Ctrl+Space`, và `can_delete = false`.
#[test]
fn loop5d_plan_key_into_parity() {
    let policies = [ComposePolicy::LINUX, ComposePolicy::TSF];
    let keys = [
        KeyKind::Char('a'),
        KeyKind::Char(' '),
        KeyKind::Backspace,
        KeyKind::Enter,
        KeyKind::Tab,
        KeyKind::CtrlSpace,
        KeyKind::Other,
    ];
    let currents: Vec<Vec<char>> = vec![vec![], vec!['t', 'ô', 'i'], vec!['a'; 255]];
    let steps = vec![
        EngineStep::pass(),
        EngineStep {
            action: textvn_core::ACTION_PASS,
            delete_count: 0,
            insert: vec![],
            flags: textvn_core::FLAG_CONSUMED,
            cursor_left: 0,
        },
        EngineStep {
            action: textvn_core::ACTION_REPLACE,
            delete_count: 1,
            insert: vec!['ệ'],
            flags: 0,
            cursor_left: 0,
        },
        EngineStep {
            action: textvn_core::ACTION_RESTORE,
            delete_count: 5,
            insert: vec!['u', 's', 'e', 'r', ' '],
            flags: textvn_core::FLAG_WORD_END,
            cursor_left: 0,
        },
        EngineStep {
            action: textvn_core::ACTION_COMMIT,
            delete_count: 0,
            insert: vec!['x', '\n'],
            flags: textvn_core::FLAG_WORD_END,
            cursor_left: 1,
        },
        EngineStep {
            action: 999,
            delete_count: 0,
            insert: vec![],
            flags: 0,
            cursor_left: 0,
        },
    ];
    let mut scratch = Vec::new();
    for policy in policies {
        for cur in &currents {
            for &key in &keys {
                for step in &steps {
                    let expected = plan_key_with(policy, cur, key, step);
                    let meta = plan_key_into(policy, cur, key, step, &mut scratch);
                    let reconstructed = textvn_session::compose::CompositionPlan {
                        delete_before: meta.delete_before,
                        text: meta.has_text.then(|| scratch.clone()),
                        end: meta.end,
                        eaten: meta.eaten,
                        cursor_left: meta.cursor_left,
                        reset_engine: meta.reset_engine,
                    };
                    assert_eq!(
                        reconstructed,
                        expected,
                        "{policy:?} cur={} {key:?}",
                        cur.len()
                    );
                }
            }
        }
    }

    // Composer::key_meta với can_delete = false khớp Composer::key.
    let mut c_ref = Composer::new(ComposePolicy {
        boundary: BoundaryPolicy::ForwardKey,
        ..ComposePolicy::LINUX
    });
    let mut c_meta = c_ref.clone();
    c_ref.set_can_delete(false);
    c_meta.set_can_delete(false);
    let mut out_ref = Commands::new();
    let mut out_meta = Commands::new();
    let step_del = EngineStep {
        action: textvn_core::ACTION_RESTORE,
        delete_count: 3,
        insert: vec!['a'],
        flags: textvn_core::FLAG_WORD_END,
        cursor_left: 0,
    };
    let _ = c_ref.key(KeyKind::Char('a'), &EngineStep::pass(), true, &mut out_ref);
    let _ = c_meta.key_meta(KeyKind::Char('a'), &EngineStep::pass(), true, &mut out_meta);
    out_ref.clear();
    out_meta.clear();
    let p_ref = c_ref.key(KeyKind::Char(' '), &step_del, true, &mut out_ref);
    let p_meta = c_meta.key_meta(KeyKind::Char(' '), &step_del, true, &mut out_meta);
    assert_eq!(
        (p_meta.end, p_meta.reset_engine, p_meta.eaten),
        (p_ref.end, p_ref.reset_engine, p_ref.eaten)
    );
    assert_eq!(out_meta.as_slice(), out_ref.as_slice());
}

/// Chẩn đoán (chạy tay): khung `textvn_*` đầu tiên của mỗi cấp phát ở trạng thái ổn định với `event_into`.
#[test]
#[ignore = "chẩn đoán: cargo test -p textvn-session --test loop5d_alloc -- --ignored --nocapture"]
fn loop5d_noi_cap_phat() {
    for policy in [ComposePolicy::LINUX, ComposePolicy::TSF] {
        let mut s = session(policy);
        let mut cmds = Commands::new();
        let mut now = 1_000;
        let _ = type_with_event_into(&mut s, &mut cmds, &mut now, SENTENCE);
        let _ = type_with_event_into(&mut s, &mut cmds, &mut now, SENTENCE);
        SITES.with(|m| m.borrow_mut().clear());
        SITE_MODE.with(|m| m.set(true));
        let n = type_with_event_into(&mut s, &mut cmds, &mut now, SENTENCE);
        SITE_MODE.with(|m| m.set(false));
        eprintln!("== {policy:?} event_into: {n}");
        SITES.with(|m| {
            let mut v: Vec<_> = m.borrow().iter().map(|(k, n)| (*n, k.clone())).collect();
            v.sort_by(|a, b| b.cmp(a));
            for (n, k) in v.iter().take(20) {
                eprintln!("{n:5}  {k}");
            }
        });
    }
    // Chẩn đoán linux-vni + doc_model
    let mut s = session_with_cfg(
        ComposePolicy::LINUX,
        r#"{"config_version":1,"auto_capitalize":false,"method":"vni"}"#,
        true,
    );
    let mut cmds = Commands::new();
    let mut now = 1_000;
    let vni = "to6i d9i ho5c tie6ng1 vie65t va2 usser ";
    for _ in 0..4 {
        let _ = type_with_event_into(&mut s, &mut cmds, &mut now, vni);
    }
    SITES.with(|m| m.borrow_mut().clear());
    SITE_MODE.with(|m| m.set(true));
    let n = type_with_event_into(&mut s, &mut cmds, &mut now, vni);
    SITE_MODE.with(|m| m.set(false));
    eprintln!("== linux-vni doc_model: {n}");
    SITES.with(|m| {
        let mut v: Vec<_> = m.borrow().iter().map(|(k, n)| (*n, k.clone())).collect();
        v.sort_by(|a, b| b.cmp(a));
        for (n, k) in v.iter().take(20) {
            eprintln!("{n:5}  {k}");
        }
    });
}
