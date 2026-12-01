// SPDX-License-Identifier: GPL-3.0-or-later
//! LOOP-5d/5e — cấp phát heap của C ABI `ime_session_event` (đường IBus/Fcitx5/Wayland/IMK) trên một câu Telex 60 phím.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use textvn_ffi::*;

struct CountingAlloc;

thread_local! {
    static ALLOC_ACTIVE: Cell<bool> = const { Cell::new(false) };
    static ALLOC_COUNT: Cell<usize> = const { Cell::new(0) };
}

thread_local! {
    static SITE_MODE: Cell<bool> = const { Cell::new(false) };
    static IN_PROBE: Cell<bool> = const { Cell::new(false) };
    static SITES: std::cell::RefCell<std::collections::HashMap<String, usize>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

fn note_site() {
    if SITE_MODE.try_with(Cell::get).unwrap_or(false)
        && !IN_PROBE.try_with(Cell::get).unwrap_or(true)
    {
        IN_PROBE.with(|p| p.set(true));
        let bt = std::backtrace::Backtrace::force_capture().to_string();
        let site = bt
            .lines()
            .map(str::trim)
            .find(|l| {
                (l.contains("textvn_session::")
                    || l.contains("textvn_core::")
                    || l.contains("textvn_ffi::"))
                    && !l.contains("loop5e_abi_alloc")
            })
            .unwrap_or("?")
            .to_string();
        SITES.with(|m| *m.borrow_mut().entry(site).or_insert(0) += 1);
        IN_PROBE.with(|p| p.set(false));
    }
}

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if ALLOC_ACTIVE.try_with(Cell::get).unwrap_or(false) {
            let _ = ALLOC_COUNT.try_with(|n| n.set(n.get().saturating_add(1)));
            note_site();
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if ALLOC_ACTIVE.try_with(Cell::get).unwrap_or(false) {
            let _ = ALLOC_COUNT.try_with(|n| n.set(n.get().saturating_add(1)));
        }
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL_ALLOC: CountingAlloc = CountingAlloc;

const SENTENCE: &str = "hoom nay tooi ddi hojc vaf vieets baif tieengs vieetj nhanh ";

fn session(caps: u32) -> *mut ime_session {
    let json = r#"{"config_version":1,"auto_capitalize":false}"#;
    let cfg = ime_session_config_v1 {
        abi_version: IME_SESSION_ABI_VERSION,
        caps: IME_SCAP_ENGINE | caps,
        config_json: json.as_ptr(),
        config_len: json.len(),
    };
    let mut s = std::ptr::null_mut();
    assert_eq!(ime_session_new(&cfg, &mut s), IME_OK);
    s
}

/// Một câu qua C ABI (down + up); `out` là bộ đệm của adapter (dùng lại như IBus/Fcitx5/IMK).
fn type_sentence(s: *mut ime_session, out: &mut ime_session_out_v1, now: &mut u64) -> usize {
    ALLOC_COUNT.with(|n| n.set(0));
    ALLOC_ACTIVE.with(|a| a.set(true));
    for c in SENTENCE.chars() {
        *now += 50;
        for kind in [IME_SEV_KEYDOWN, IME_SEV_KEYUP] {
            let e = ime_session_event_v1 {
                abi_version: IME_SESSION_ABI_VERSION,
                kind,
                vk: if c == ' ' {
                    0x20
                } else {
                    c.to_ascii_uppercase() as u32
                },
                ch: c as u32,
                mods: 0,
                now_ms: *now,
                text: std::ptr::null(),
                text_len: 0,
                arg: 0,
            };
            let rc = ime_session_event(s, &e, out);
            assert_eq!(rc, IME_OK);
        }
    }
    ALLOC_ACTIVE.with(|a| a.set(false));
    ALLOC_COUNT.with(Cell::get)
}

#[test]
fn loop5e_c_abi_khong_anh_chup_cap_phat_on_dinh() {
    for (name, caps) in [
        (
            "linux",
            IME_SCAP_PREEDIT | IME_SCAP_FORWARD_KEY | IME_SCAP_POLICY_LINUX,
        ),
        (
            "imk",
            IME_SCAP_PREEDIT | IME_SCAP_FORWARD_KEY | IME_SCAP_POLICY_IMK,
        ),
    ] {
        let s = session(caps);
        let mut out = ime_session_out_v1::new();
        let mut now = 1_000;
        let a = type_sentence(s, &mut out, &mut now);
        let b = type_sentence(s, &mut out, &mut now);
        let c = type_sentence(s, &mut out, &mut now);
        eprintln!("LOOP-5e C ABI {name}: {a} / {b} / {c}");
        // Gate (CHỐT HY-LOOP5D-SNAPSHOT → B): trước LOOP-5e cả hai ≈ 2 940–3 000 cấp phát / câu 60 phím (ảnh chụp
        // `Session::clone()` mỗi sự kiện). LOOP-5e: Linux 0, IMK 91 (bộ lập kế hoạch `plan_imk` chép chuỗi).
        // LOOP-5f: IMK 0 (`plan_imk_ref` mượn chữ + kế hoạch cỡ cố định + bộ đệm dùng lại). Cả hai PHẢI = 0.
        assert_eq!(
            c, 0,
            "{name}: {c} cấp phát / câu ở trạng thái ổn định (phải = 0 — LOOP-5e/5f)"
        );
        ime_session_free(s);
    }
}

/// Chẩn đoán (chạy tay): nơi cấp phát của đường IMK ở trạng thái ổn định.
#[test]
#[ignore = "chẩn đoán: cargo test -p textvn-ffi --test loop5e_abi_alloc -- --ignored --nocapture"]
fn loop5e_noi_cap_phat_imk() {
    let s = session(IME_SCAP_PREEDIT | IME_SCAP_FORWARD_KEY | IME_SCAP_POLICY_IMK);
    let mut out = ime_session_out_v1::new();
    let mut now = 1_000;
    let _ = type_sentence(s, &mut out, &mut now);
    let _ = type_sentence(s, &mut out, &mut now);
    SITE_MODE.with(|m| m.set(true));
    let n = type_sentence(s, &mut out, &mut now);
    SITE_MODE.with(|m| m.set(false));
    eprintln!("imk steady: {n}");
    SITES.with(|m| {
        let mut v: Vec<_> = m.borrow().iter().map(|(k, n)| (*n, k.clone())).collect();
        v.sort_by(|a, b| b.cmp(a));
        for (n, k) in v.iter().take(15) {
            eprintln!("{n:5}  {k}");
        }
    });
    ime_session_free(s);
}
