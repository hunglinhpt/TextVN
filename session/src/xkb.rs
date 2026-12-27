// SPDX-License-Identifier: GPL-3.0-or-later
//! WL-1a (G22) — phím Linux (keysym X11/XKB) → `(vk, ch, mods)` chuẩn của engine/session (P0-2 §1): MỘT nguồn
//! cho adapter Rust Linux (Wayland input-method-v2 `adapters/linux-wayland-im`).
//!
//! Ngữ nghĩa = ĐƯỜNG GÕ của IBus (`adapters/linux-ibus/src/keymap.c`: `textvn_ibus_map_key`,
//! `textvn_ibus_modifier_kind`, `textvn_ibus_mods`) — Wayland nhận cùng không gian keysym qua libxkbcommon.
//! Test `session/tests/xkb.rs` ghim từng nhánh. SF-12 (G22): IBus `textvn_ibus_map_key`, Fcitx5 `mapFcitxKey`
//! và phím sống Trợ lý Linux đều gọi C ABI `ime_keysym_to_vk_ch` → [`keysym_to_vk_ch_with`] — adapter chỉ
//! đưa bảng Unicode của toolkit (`ibus_keyval_to_unicode` / `fcitx::Key::keySymToUnicode`).

/// VK chuẩn (P0-2 §1) mà adapter Linux đưa engine/session.
pub mod vk {
    /// Backspace.
    pub const BACK: u32 = 0x08;
    /// Tab.
    pub const TAB: u32 = 0x09;
    /// Enter.
    pub const RETURN: u32 = 0x0D;
    /// Shift (phím chuyển Việt/Anh — SF-2).
    pub const SHIFT: u32 = 0x10;
    /// Ctrl.
    pub const CONTROL: u32 = 0x11;
    /// Alt/Super/Lock… (mọi modifier khác — chỉ để huỷ chord đang chờ).
    pub const MENU: u32 = 0x12;
    /// Escape.
    pub const ESCAPE: u32 = 0x1B;
    /// Space.
    pub const SPACE: u32 = 0x20;
}

/// Loại modifier của một keysym (như `lc_modifier`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modifier {
    /// Không phải phím modifier.
    None,
    /// Control_L/R.
    Ctrl,
    /// Shift_L/R.
    Shift,
    /// Alt/Meta/Super/Hyper/Caps_Lock/Shift_Lock/Num_Lock/ISO_Level3/5_Shift/Mode_switch.
    Other,
}

/// Phân loại modifier (khớp `textvn_ibus_modifier_kind`).
#[must_use]
pub fn modifier_kind(keysym: u32) -> Modifier {
    match keysym {
        0xffe3 | 0xffe4 => Modifier::Ctrl,
        0xffe1 | 0xffe2 => Modifier::Shift,
        0xffe9 | 0xffea | 0xffe7 | 0xffe8 | 0xffeb | 0xffec | 0xffed | 0xffee | 0xffe5 | 0xffe6
        | 0xff7f | 0xfe03 | 0xfe11 | 0xff7e => Modifier::Other,
        _ => Modifier::None,
    }
}

/// VK của phím modifier (khớp `lc_modifier_vk`).
#[must_use]
pub fn modifier_vk(m: Modifier) -> u32 {
    match m {
        Modifier::Ctrl => vk::CONTROL,
        Modifier::Shift => vk::SHIFT,
        Modifier::Other => vk::MENU,
        Modifier::None => 0,
    }
}

/// Ký tự Unicode của keysym (phần của `ibus_keyval_to_unicode` mà bộ gõ dùng: Latin-1, keysym Unicode,
/// keypad). 0 = không sinh ký tự (mũi tên, F-key, modifier…). Chưa có: bảng keysym cũ Latin-2…8 (layout
/// Wayland hiện đại phát keysym Unicode cho chữ có dấu).
#[must_use]
pub fn keysym_to_unicode(keysym: u32) -> u32 {
    match keysym {
        0x20..=0x7e | 0xa0..=0xff => keysym,
        // keysym Unicode `0x01xxxxxx` (như `gdk/ibus_keyval_to_unicode`).
        k if k & 0xff00_0000 == 0x0100_0000 => k & 0x00ff_ffff,
        0xffb0..=0xffb9 => u32::from(b'0') + (keysym - 0xffb0),
        0xffaa => u32::from(b'*'),
        0xffab => u32::from(b'+'),
        0xffac => u32::from(b','),
        0xffad => u32::from(b'-'),
        0xffae => u32::from(b'.'),
        0xffaf => u32::from(b'/'),
        0xffbd => u32::from(b'='),
        _ => 0,
    }
}

/// keysym phím thường → `(vk, ch)` (đường gõ IBus/Fcitx5/Wayland). Modifier: dùng [`key`].
#[must_use]
pub fn keysym_to_vk_ch(keysym: u32) -> (u32, u32) {
    keysym_to_vk_ch_with(keysym, 0)
}

/// Như [`keysym_to_vk_ch`] nhưng `ch` lấy từ bảng Unicode của toolkit (`toolkit_ch`, 0 = toolkit không
/// biết/không sinh ký tự ⇒ bảng dựng sẵn [`keysym_to_unicode`]) — SF-12: luật phím đặc biệt + VK một
/// nguồn, toolkit chỉ góp bảng keysym cũ (Latin-2…8) mà bảng dựng sẵn chưa có. Phím đặc biệt (Backspace,
/// Tab/KP_Tab/ISO_Left_Tab, Enter/KP_Enter/ISO_Enter, Escape, KP_Space) bỏ qua `toolkit_ch`.
#[must_use]
pub fn keysym_to_vk_ch_with(keysym: u32, toolkit_ch: u32) -> (u32, u32) {
    match keysym {
        0xff08 => return (vk::BACK, 0),
        0xff09 | 0xff89 | 0xfe20 => return (vk::TAB, 0),
        0xff0d | 0xff8d | 0xfe34 => return (vk::RETURN, 0),
        0xff1b => return (vk::ESCAPE, 0),
        0xff52 => return (textvn_core::keymap::vk::UP, 0),
        0xff54 => return (textvn_core::keymap::vk::DOWN, 0),
        0xff80 => return (vk::SPACE, u32::from(b' ')),
        _ => {}
    }
    let ch = if toolkit_ch != 0 {
        toolkit_ch
    } else {
        keysym_to_unicode(keysym)
    };
    let vk = if (u32::from(b'a')..=u32::from(b'z')).contains(&keysym) {
        keysym - u32::from(b'a') + u32::from(b'A')
    } else if keysym < 0x80 {
        keysym
    } else {
        0
    };
    (vk, ch)
}

/// Một phím bất kỳ → `(vk, ch)` như IBus đưa session: modifier ⇒ VK modifier, `ch = 0`; còn lại
/// [`keysym_to_vk_ch`].
#[must_use]
pub fn key(keysym: u32) -> (u32, u32) {
    match modifier_kind(keysym) {
        Modifier::None => keysym_to_vk_ch(keysym),
        m => (modifier_vk(m), 0),
    }
}

/// Trạng thái modifier hiệu lực (theo tên modifier XKB) → bit `MOD_*` của core (khớp `textvn_ibus_mods`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ModState {
    /// Shift.
    pub shift: bool,
    /// Control.
    pub ctrl: bool,
    /// Mod1 (Alt).
    pub alt: bool,
    /// Mod4 / Super / Hyper.
    pub super_: bool,
    /// Meta.
    pub meta: bool,
    /// Lock (Caps Lock).
    pub caps: bool,
}

impl ModState {
    /// Bit `textvn_core::keymap::MOD_*`.
    #[must_use]
    pub fn mods(self) -> u32 {
        use textvn_core::keymap::{MOD_ALT, MOD_CAPS, MOD_CTRL, MOD_META, MOD_SHIFT, MOD_SUPER};
        let mut m = 0;
        if self.shift {
            m |= MOD_SHIFT;
        }
        if self.ctrl {
            m |= MOD_CTRL;
        }
        if self.alt {
            m |= MOD_ALT;
        }
        if self.super_ {
            m |= MOD_SUPER;
        }
        if self.meta {
            m |= MOD_META;
        }
        if self.caps {
            m |= MOD_CAPS;
        }
        m
    }
}
