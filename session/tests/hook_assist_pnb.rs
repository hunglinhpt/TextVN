// SPDX-License-Identifier: GPL-3.0-or-later
//! HK-11 (E209): Trợ lý ở chế độ hook — positive / negative / boundary.
use textvn_config::{AssistMode, Config};
use textvn_session::assist::{IDLE_MS_FAST, SENTENCE_MAX_CHARS};
use textvn_session::hook_assist::{plan_fix_injection, HookAssist, TERMINAL_EXES};
use textvn_session::hook_rules::{InjectStep, SELECTION_GUARD_CHAR};

const BAD: &str = "tôi đi đi học ở trường";
fn glyphs(s: &str) -> usize {
    s.chars().count()
}
fn hook() -> HookAssist {
    HookAssist::new(Config::default())
}

#[test]
fn e209_p_mac_dinh_dung_go_1_giay_cau_loi_co_bang_va_sua_dung() {
    let mut h = hook();
    assert!(h.active("notepad.exe", false));
    assert_eq!(h.note_typing(1), 1_000);
    let p = h.check(BAD).expect("câu lặp từ phải có bảng gợi ý");
    let fix = p.plan_pick(0, BAD, glyphs).expect("lặp từ sửa được");
    let head = BAD.strip_suffix(fix.original_tail.as_str()).unwrap();
    assert_eq!(format!("{head}{}", fix.replacement), "tôi đi học ở trường");
    assert_eq!(fix.delete_glyphs as usize, glyphs(&fix.original_tail));
    let all = h.plan_all(&p, BAD, glyphs).expect("sửa tất cả");
    assert_eq!(all.replacement, fix.replacement);
}

#[test]
fn e209_n_cau_sach_o_mat_khau_terminal_tat_tro_ly() {
    let mut h = hook();
    assert!(h.check("tôi đi học ở trường").is_none());
    assert!(!h.active("notepad.exe", true), "ô mật khẩu");
    for t in TERMINAL_EXES {
        assert!(!h.active(t, false), "{t}");
        assert!(!h.active(&t.to_uppercase(), false), "{t}");
    }
    h.set_enabled(false);
    assert!(!h.active("notepad.exe", false), "tắt ở khay");
    // Nạp lại config không được tự bật lại công tắc khay.
    h.configure(Config::default());
    assert!(!h.active("notepad.exe", false));
    let mut off = Config::default();
    off.assist.mode = AssistMode::Off;
    assert!(!HookAssist::new(off).active("notepad.exe", false));
    let mut app = Config::default();
    app.assist.per_app.insert("Winword.exe".into(), false);
    let app = HookAssist::new(app);
    assert!(!app.active("winword.exe", false));
    assert!(app.active("notepad.exe", false));
}

#[test]
fn e209_n_cau_da_doi_thi_khong_sua() {
    let h = hook();
    let p = h.check(BAD).unwrap();
    for live in ["", "tôi đi đi học ở trường ", "tôi đi đi học"] {
        assert!(p.plan_pick(0, live, glyphs).is_none(), "{live:?}");
        assert!(h.plan_all(&p, live, glyphs).is_none(), "{live:?}");
    }
    assert!(p.plan_pick(p.issues.len(), BAD, glyphs).is_none());
}

#[test]
fn e209_b_nhip_go_nhanh_va_so_tu_toi_thieu() {
    let mut h = hook();
    let mut last = 0;
    for i in 0..20u64 {
        last = h.note_typing(1 + i * 60);
    }
    assert_eq!(last, IDLE_MS_FAST, "gõ nhanh: nửa giây");
    assert!(h.check("đi đi").is_none(), "2 từ: chưa đủ ngữ cảnh");
    assert!(h.check("tôi đi đi").is_some(), "3 từ");
}

#[test]
fn e209_b_chuoi_phim_sua_dai_khong_bi_cat() {
    let back = InjectStep::Key {
        vk: 0x08,
        extended: false,
    };
    // Dài hơn trần 64 của phép thay một từ: vẫn phải xoá ĐỦ.
    for n in [1u32, 64, 65, 200, SENTENCE_MAX_CHARS as u32 * 2] {
        let s = plan_fix_injection(n, "đi").unwrap();
        assert_eq!(s[0], InjectStep::Unicode(SELECTION_GUARD_CHAR));
        assert_eq!(s.iter().filter(|x| **x == back).count(), n as usize + 1);
        assert_eq!(s.last(), Some(&InjectStep::Unicode('i' as u16)));
    }
    assert!(plan_fix_injection(0, "đi").is_none());
    assert!(plan_fix_injection(SENTENCE_MAX_CHARS as u32 * 2 + 1, "đi").is_none());
    assert!(plan_fix_injection(3, "a\nb").is_none(), "không tự gõ Enter");
    // Xoá không thay (từ lặp cuối câu) hợp lệ.
    assert_eq!(plan_fix_injection(3, "").unwrap().len(), 5);
}
