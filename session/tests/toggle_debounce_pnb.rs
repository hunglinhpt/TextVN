// SPDX-License-Identifier: GPL-3.0-or-later
//! QA-PNB-1 / E11 / E133 — luật debounce phím chuyển Việt/Anh, MỘT nguồn cho session (Ctrl+Shift), khay (bật/tắt
//! toàn cục) và TSF (phím tắt): dương / âm / biên, đồng hồ lùi, nhiều luồng.

use std::sync::atomic::AtomicU64;
use std::sync::Arc;

use textvn_session::toggle::{
    claim_debounced, within_debounce, ToggleOutcome, ToggleState, MOD_CTRL, MOD_SHIFT,
    TOGGLE_DEBOUNCE_MS, VK_CONTROL, VK_SHIFT,
};

const W: u64 = TOGGLE_DEBOUNCE_MS;

#[test]
fn e11_duong_lan_dau_va_sau_cua_so_duoc_chot() {
    let cell = AtomicU64::new(0);
    assert!(claim_debounced(&cell, 10_000, W), "lần đầu luôn được");
    assert!(
        claim_debounced(&cell, 10_000 + W, W),
        "đúng hết cửa sổ ⇒ được"
    );
    assert!(claim_debounced(&cell, 10_000 + 10 * W, W));
}

#[test]
fn e11_am_trong_cua_so_bi_chan() {
    let cell = AtomicU64::new(0);
    assert!(claim_debounced(&cell, 10_000, W));
    for dt in [0, 1, 100, W - 1] {
        assert!(
            !claim_debounced(&cell, 10_000 + dt, W),
            "+{dt} ms trong cửa sổ ⇒ chặn"
        );
    }
}

#[test]
fn e11_bien_cua_so() {
    assert!(
        within_debounce(1_000, 1_000 + W - 1, W),
        "W−1 ms ⇒ còn trong cửa sổ"
    );
    assert!(
        !within_debounce(1_000, 1_000 + W, W),
        "đúng W ms ⇒ hết cửa sổ"
    );
    assert!(
        !within_debounce(1_000, 1_000, 0),
        "cửa sổ 0 ⇒ không bao giờ chặn"
    );
    // Lần đầu ngay sau khởi động (đồng hồ nhỏ hơn cửa sổ) vẫn được — trước E133 bị chặn khi `now < W`.
    let cell = AtomicU64::new(0);
    assert!(claim_debounced(&cell, 100, W));
    // Không tràn ở biên u64.
    assert!(within_debounce(u64::MAX - 1, u64::MAX, W));
    assert!(!within_debounce(0, u64::MAX, W));
}

#[test]
fn e133_dong_ho_lui_khong_chan_bat_tat() {
    let cell = AtomicU64::new(0);
    assert!(claim_debounced(&cell, 10_000_000, W));
    // Người dùng chỉnh giờ LÙI 1 giờ ⇒ lần bấm kế vẫn chuyển được (trước đây bị chặn tới khi vượt mốc cũ).
    let back = 10_000_000 - 3_600_000;
    assert!(
        claim_debounced(&cell, back, W),
        "đồng hồ lùi không được chặn"
    );
    // Mốc mới là thời điểm sau khi lùi ⇒ debounce tính lại từ đó.
    assert!(!claim_debounced(&cell, back + 1, W));
    assert!(claim_debounced(&cell, back + W, W));
}

#[test]
fn e133_session_ctrl_shift_dong_ho_lui() {
    let mut t = ToggleState::new();
    let fire = |t: &mut ToggleState, now: u64| {
        let _ = t.on_key_down(VK_CONTROL, MOD_CTRL, now);
        let _ = t.on_key_down(VK_SHIFT, MOD_CTRL | MOD_SHIFT, now);
        t.on_key_up(VK_SHIFT, now)
    };
    assert_eq!(fire(&mut t, 50_000), ToggleOutcome::ToggleViEn);
    assert_eq!(
        fire(&mut t, 50_000 + W - 1),
        ToggleOutcome::None,
        "âm: trong cửa sổ"
    );
    assert_eq!(
        fire(&mut t, 20_000),
        ToggleOutcome::ToggleViEn,
        "đồng hồ lùi ⇒ vẫn chuyển (E133)"
    );
    assert_eq!(
        fire(&mut t, 20_000 + W),
        ToggleOutcome::ToggleViEn,
        "biên: đúng W ms"
    );
}

#[test]
fn e11_nhieu_luong_cung_luc_chi_mot_thang() {
    for _ in 0..50 {
        let cell = Arc::new(AtomicU64::new(0));
        let wins: usize = (0..8)
            .map(|_| {
                let c = Arc::clone(&cell);
                std::thread::spawn(move || usize::from(claim_debounced(&c, 77_777, W)))
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|h| h.join().unwrap())
            .sum();
        assert_eq!(wins, 1, "8 luồng cùng thời điểm ⇒ đúng một lần chuyển");
    }
}
