// SPDX-License-Identifier: GPL-3.0-or-later
//! WL-1a — `textvn_session::xkb` = đường gõ của IBus (`adapters/linux-ibus/src/keymap.c`): mỗi dòng bảng là một
//! nhánh/biên của bản C cũ. SF-12 (G22): IBus/Fcitx5/phím sống Trợ lý gọi C ABI `ime_keysym_to_vk_ch` →
//! [`keysym_to_vk_ch_with`]; test đọc mã C chặn bảng phím bị chép lại vào adapter.

use textvn_core::keymap::{MOD_ALT, MOD_CAPS, MOD_CTRL, MOD_META, MOD_SHIFT, MOD_SUPER};
use textvn_session::xkb::{
    key, keysym_to_vk_ch, keysym_to_vk_ch_with, modifier_kind, vk, ModState, Modifier,
};

#[test]
fn xkb_phim_thuong_khop_textvn_ibus_map_key() {
    let cases: &[(u32, (u32, u32), &str)] = &[
        (0xff08, (vk::BACK, 0), "BackSpace"),
        (0xff09, (vk::TAB, 0), "Tab"),
        (0xff89, (vk::TAB, 0), "KP_Tab"),
        (0xfe20, (vk::TAB, 0), "ISO_Left_Tab (Shift+Tab)"),
        (0xff0d, (vk::RETURN, 0), "Return — ch 0, engine nhận qua vk"),
        (0xff8d, (vk::RETURN, 0), "KP_Enter"),
        (0xfe34, (vk::RETURN, 0), "ISO_Enter"),
        (0xff1b, (vk::ESCAPE, 0), "Escape"),
        (0xff80, (vk::SPACE, ' ' as u32), "KP_Space"),
        (0x20, (0x20, 0x20), "space"),
        (
            'a' as u32,
            ('A' as u32, 'a' as u32),
            "chữ thường → vk chữ hoa",
        ),
        ('z' as u32, ('Z' as u32, 'z' as u32), "z"),
        ('W' as u32, ('W' as u32, 'W' as u32), "chữ hoa"),
        ('9' as u32, ('9' as u32, '9' as u32), "số"),
        ('[' as u32, ('[' as u32, '[' as u32), "dấu"),
        (0x7e, (0x7e, 0x7e), "asciitilde"),
        (0xe0, (0, 0xe0), "à Latin-1: vk 0 (≥ 0x80), engine dùng ch"),
        (0x0100_1ea1, (0, 0x1ea1), "keysym Unicode ạ"),
        (0x0100_0041, (0, 0x41), "keysym Unicode dải thấp (như gdk)"),
        (0xffb5, (0, '5' as u32), "KP_5"),
        (0xffae, (0, '.' as u32), "KP_Decimal"),
        (0xffbd, (0, '=' as u32), "KP_Equal"),
        (0xff51, (0, 0), "Left"),
        (0xffff, (0, 0), "Delete"),
        (0xffbe, (0, 0), "F1"),
    ];
    for (ks, want, what) in cases {
        assert_eq!(keysym_to_vk_ch(*ks), *want, "{what} (keysym {ks:#x})");
    }
}

#[test]
fn xkb_modifier_khop_textvn_ibus_modifier_kind_va_lc_modifier_vk() {
    for ks in [0xffe3, 0xffe4] {
        assert_eq!(modifier_kind(ks), Modifier::Ctrl);
        assert_eq!(key(ks), (vk::CONTROL, 0));
    }
    for ks in [0xffe1, 0xffe2] {
        assert_eq!(modifier_kind(ks), Modifier::Shift);
        assert_eq!(key(ks), (vk::SHIFT, 0));
    }
    // Alt_L/R, Meta_L/R, Super_L/R, Hyper_L/R, Caps_Lock, Shift_Lock, Num_Lock, ISO_Level3/5_Shift, Mode_switch.
    for ks in [
        0xffe9, 0xffea, 0xffe7, 0xffe8, 0xffeb, 0xffec, 0xffed, 0xffee, 0xffe5, 0xffe6, 0xff7f,
        0xfe03, 0xfe11, 0xff7e,
    ] {
        assert_eq!(modifier_kind(ks), Modifier::Other, "{ks:#x}");
        assert_eq!(key(ks), (vk::MENU, 0), "{ks:#x}");
    }
    assert_eq!(modifier_kind('a' as u32), Modifier::None);
    assert_eq!(key('a' as u32), ('A' as u32, 'a' as u32));
}

#[test]
fn xkb_mods_khop_textvn_ibus_mods() {
    assert_eq!(ModState::default().mods(), 0);
    let all = ModState {
        shift: true,
        ctrl: true,
        alt: true,
        super_: true,
        meta: true,
        caps: true,
    };
    assert_eq!(
        all.mods(),
        MOD_SHIFT | MOD_CTRL | MOD_ALT | MOD_SUPER | MOD_META | MOD_CAPS
    );
    assert_eq!(
        ModState {
            ctrl: true,
            shift: true,
            ..Default::default()
        }
        .mods(),
        MOD_CTRL | MOD_SHIFT
    );
}

/// Bản C còn sống tới khi gọi về Rust: mọi nhánh đã chép phải còn trong `keymap.c` (đếm số `case`).
#[test]
fn xkb_ban_c_ibus_con_dung_cac_nhanh_da_chep() {
    let c = include_str!("../../adapters/linux-ibus/src/keymap.c");
    let grab = |sig: &str| -> String {
        let i = c.find(sig).unwrap_or_else(|| panic!("còn `{sig}`"));
        let end = c[i..].find("\n}\n").expect("thân hàm");
        c[i..i + end].to_string()
    };
    // SF-12 (G22): IBus chỉ góp bảng Unicode của nó — luật phím/VK ở `session::xkb`.
    let map = grab("void textvn_ibus_map_key(");
    assert!(
        map.contains(
            "ime_keysym_to_vk_ch((uint32_t)keyval, ibus_keyval_to_unicode(keyval), vk, ch)"
        ),
        "textvn_ibus_map_key phải gọi C ABI một nguồn"
    );
    assert_eq!(
        map.matches("case ").count() + map.matches("IBUS_KEY_").count(),
        0,
        "bảng phím chép lại trong keymap.c (G22 — sửa session/src/xkb.rs)"
    );
    let kind = grab("lc_modifier textvn_ibus_modifier_kind(");
    assert_eq!(
        kind.matches("case IBUS_KEY_").count(),
        18,
        "số keysym modifier"
    );
    let mods = grab("uint32_t textvn_ibus_mods(");
    for k in [
        "IBUS_SHIFT_MASK",
        "IBUS_CONTROL_MASK",
        "IBUS_MOD1_MASK",
        "IBUS_MOD4_MASK",
        "IBUS_META_MASK",
        "IBUS_LOCK_MASK",
    ] {
        assert!(mods.contains(k), "textvn_ibus_mods đổi `{k}`");
    }
}

/// SF-12: `ch` theo bảng Unicode của toolkit (bảng keysym cũ Latin-2…8 mà bảng dựng sẵn chưa có), phím đặc
/// biệt bỏ qua toolkit, 0 = toolkit không biết ⇒ bảng dựng sẵn.
#[test]
fn sf12_toolkit_ch_chi_thay_bang_unicode() {
    // Latin-2 `aogonek` 0x1b1 → ą (U+0105): toolkit biết, bảng dựng sẵn chưa.
    assert_eq!(keysym_to_vk_ch(0x1b1), (0, 0));
    assert_eq!(keysym_to_vk_ch_with(0x1b1, 0x105), (0, 0x105));
    // Phím đặc biệt: gdk trả ''/'	'/0x7f… nhưng luật phím là một nguồn.
    assert_eq!(keysym_to_vk_ch_with(0xff0d, 0x0d), (vk::RETURN, 0));
    assert_eq!(keysym_to_vk_ch_with(0xff09, 0x09), (vk::TAB, 0));
    assert_eq!(keysym_to_vk_ch_with(0xfe20, 0), (vk::TAB, 0));
    assert_eq!(keysym_to_vk_ch_with(0xff08, 0x08), (vk::BACK, 0));
    // Chữ ASCII: VK chữ hoa giữ nguyên dù toolkit đưa ch.
    assert_eq!(
        keysym_to_vk_ch_with('a' as u32, 'a' as u32),
        ('A' as u32, 'a' as u32)
    );
    // Toolkit 0 ⇒ bảng dựng sẵn (Wayland không có bảng toolkit).
    assert_eq!(keysym_to_vk_ch_with(0x0100_1ea1, 0), (0, 0x1ea1));
}

/// SF-12 (G22): Fcitx5 và phím sống Trợ lý Linux không còn bảng phím riêng.
#[test]
fn sf12_fcitx5_va_linux_common_goi_c_abi_mot_nguon() {
    let fx = include_str!("../../adapters/linux-fcitx5/src/engine.cpp");
    let i = fx
        .find("void mapFcitxKey(const fcitx::Key &key, uint32_t *vk, uint32_t *ch) {")
        .expect("còn mapFcitxKey");
    let body = &fx[i..i + fx[i..]
        .find(
            "
}
",
        )
        .expect("thân hàm")];
    assert!(
        body.contains("ime_keysym_to_vk_ch(") && body.contains("keySymToUnicode(sym)"),
        "mapFcitxKey phải gọi C ABI một nguồn"
    );
    assert!(
        !body.contains("case ") && !body.contains("FcitxKey_"),
        "bảng phím chép lại trong mapFcitxKey (G22)"
    );
    let lc = include_str!("../../adapters/linux-common/src/compose.c");
    assert!(
        !lc.contains("lc_keysym_to_vk_ch"),
        "linux-common có lại bản sao keysym → (vk, ch) (G22)"
    );
    assert!(lc.contains("ime_keysym_to_vk_ch(keysym, 0, &vk, &ch)"));
}
