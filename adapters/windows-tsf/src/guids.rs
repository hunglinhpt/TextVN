// SPDX-License-Identifier: GPL-3.0-or-later
//! GUIDs và hằng số chính thức của TextVN TSF (P1-1 §1).

#[cfg(windows)]
use windows::core::GUID;

#[cfg(windows)]
pub const CLSID_TEXTVN_TIP: GUID = GUID::from_u128(0x6F2B9C31_8E47_4D2A_9C84_1D5A3E70F9B8);
#[cfg(windows)]
pub const PROFILE_TEXTVN: GUID = GUID::from_u128(0xC4A91F52_77B3_4E19_8A6D_2F8C0B6E5A13);
#[cfg(windows)]
pub const DISPATTR_TEXTVN: GUID = GUID::from_u128(0x9D2E7A44_1B5C_4F63_A086_33D15E4C7B21);
pub const LANGID_VI: u16 = 0x042A; // vi-VN
pub const LANGID_EN: u16 = 0x0409; // en-US
pub const GUID_PRESERVED_TOGGLE: GUID = GUID::from_u128(0x7A5B8C2D_3E4F_4A1B_9C8D_5E6F7A8B9C0D);
/// R2-133: Alt+1..3 — áp gợi ý thứ n của popup trợ lý đang hiện. Tổ hợp Alt là
/// `WM_SYSKEYDOWN`: TSF không đưa vào key sink, chỉ preserved key mới nhận được
/// (đo thật: Alt+1 chỉ thấy ở key trace). (`…E601` từng là Alt+Space — R2-136
/// bỏ; không tái dùng GUID đó.)
#[cfg(windows)]
pub const GUID_PRESERVED_ALT1: GUID = GUID::from_u128(0x2C6F1E83_5A4D_4B7E_8F19_A3D2C4B5E611);
#[cfg(windows)]
pub const GUID_PRESERVED_ALT2: GUID = GUID::from_u128(0x2C6F1E83_5A4D_4B7E_8F19_A3D2C4B5E612);
#[cfg(windows)]
pub const GUID_PRESERVED_ALT3: GUID = GUID::from_u128(0x2C6F1E83_5A4D_4B7E_8F19_A3D2C4B5E613);
/// E221: Ctrl+Alt+E (Bảng Emoji), Ctrl+Alt+M (định dạng công thức). Ở ứng dụng cổ điển (Notepad cũ, Notepad++) phím có
/// Alt không tới key sink, như Alt+1..3.
#[cfg(windows)]
pub const GUID_PRESERVED_EMOJI: GUID = GUID::from_u128(0x2C6F1E83_5A4D_4B7E_8F19_A3D2C4B5E621);
#[cfg(windows)]
pub const GUID_PRESERVED_MATH_MODE: GUID = GUID::from_u128(0x2C6F1E83_5A4D_4B7E_8F19_A3D2C4B5E622);
/// MATH-3: Ctrl+Alt+Space — mở Quick Math Symbol Palette qua session (G22).
#[cfg(windows)]
pub const GUID_PRESERVED_MATH_PALETTE: GUID =
    GUID::from_u128(0x2C6F1E83_5A4D_4B7E_8F19_A3D2C4B5E623);
/// MATH-4: Ctrl+Alt+V — Smart Formula Paste qua session (G8/G22).
#[cfg(windows)]
pub const GUID_PRESERVED_MATH_PASTE: GUID = GUID::from_u128(0x2C6F1E83_5A4D_4B7E_8F19_A3D2C4B5E624);
/// E258 (#522): Ctrl+Shift+F9 — chuyển mã / sửa chữ lỗi font vùng bôi đen; đăng ký preserved key
/// như E221 để Word (Unlink Fields), Electron/VS Code và ứng dụng có accelerator không nuốt trước TIP.
#[cfg(windows)]
pub const GUID_PRESERVED_TRANSCODE: GUID = GUID::from_u128(0x2C6F1E83_5A4D_4B7E_8F19_A3D2C4B5E625);
