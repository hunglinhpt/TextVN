// SPDX-License-Identifier: GPL-3.0-or-later
//! EMOJI-6f — dòng cuối bảng gợi ý `:` "Mở bảng emoji đầy đủ…": session là MỘT nguồn (lệnh `EmojiOpenBrowser` / ABI kind 19),
//! mỗi OS chỉ làm phần của OS — mở cửa sổ. Gate khoá dây nối (không biên dịch được C/Swift trên máy Windows dev):
//! dương (mỗi OS có đường nhận lệnh + vẽ nhãn chung), âm (không OS nào tự dựng chữ riêng), biên (số 19 khớp 4 nơi).

use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("đọc {rel}: {e}"))
}

/// Biên: số lệnh ABI 19 khớp ở Rust + 3 bản header C (Linux/ffi, macOS app, macOS IMK).
#[test]
fn e6f_kind_19_khop_bon_noi() {
    let rs = read("ffi/src/session_abi.rs");
    assert!(
        rs.contains("pub const IME_SCMD_EMOJI_OPEN_BROWSER: u32 = 19;"),
        "ffi thiếu hằng"
    );
    for h in [
        "ffi/include/textvn_ffi.h",
        "adapters/macos-app/Sources/CTextVNFFI/include/textvn_ffi.h",
        "adapters/macos-imk/Sources/CTextVNFFI/include/textvn_ffi.h",
    ] {
        assert!(
            read(h).contains("#define IME_SCMD_EMOJI_OPEN_BROWSER 19u"),
            "{h} thiếu hoặc sai số"
        );
    }
    assert!(read("cli/src/verify.rs").contains("IME_SCMD_EMOJI_OPEN_BROWSER"));
}

/// Dương: Windows (khay mở Bảng Emoji qua IPC), Linux (IBus + Fcitx5 chạy `textvn-settings --emoji`), macOS (IMK báo cho app).
#[test]
fn e6f_moi_os_co_duong_mo_bang_day_du() {
    // Windows: TSF gửi lệnh IPC lên khay (đường Ctrl+Alt+E đã mở Bảng Emoji đầy đủ).
    let tsf = read("adapters/windows-tsf/src/edit_session.rs");
    assert!(
        tsf.contains("C::EmojiOpenBrowser")
            && tsf.contains("send_command_async(textvn_ipc::Message::OpenEmojiPicker)"),
        "TSF không xử lý EmojiOpenBrowser"
    );
    // Linux: lớp chung chuyển SCMD 19 thành op; hai adapter gắn op mở `--emoji`.
    assert!(read("adapters/linux-common/src/drive.c").contains("case IME_SCMD_EMOJI_OPEN_BROWSER:"));
    assert!(read("adapters/linux-common/include/lc_drive.h").contains("(*emoji_open_browser)"));
    let ibus = read("adapters/linux-ibus/src/engine.c");
    assert!(ibus.contains("ops.emoji_open_browser = drive_op_emoji_open_browser;"));
    assert!(ibus.contains("launch_settings_arg(\"--emoji\")"));
    let fcitx = read("adapters/linux-fcitx5/src/engine.cpp");
    assert!(fcitx.contains("driveOps.emoji_open_browser = &TextVNEngine::driveOpEmojiOpenBrowser;"));
    assert!(fcitx.contains("launchSettings(\"--emoji\")"));
    // macOS: IMK phát thông báo liên tiến trình, TextVN.app lắng nghe CÙNG chuỗi và mở cửa sổ.
    let imk = read("adapters/macos-imk/Sources/IMKLib/TextVNInputController.swift");
    let app = read("adapters/macos-app/Sources/TextVNAppLib/AppDelegate.swift");
    assert!(imk.contains("case UInt32(IME_SCMD_EMOJI_OPEN_BROWSER):"));
    let name = "vn.textvn.openEmojiBrowser";
    assert!(
        imk.contains(&format!("\"{name}\"")),
        "IMK thiếu tên thông báo"
    );
    assert!(
        app.contains(&format!("Notification.Name(\"{name}\")")),
        "app thiếu tên thông báo"
    );
    assert!(
        app.contains("handleOpenEmojiBrowserNotification")
            && app.contains("self?.openEmojiBrowser()")
    );
}

/// Âm: nhãn dòng cuối chỉ đến từ danh mục chữ chung — không OS nào gõ cứng chữ "Mở bảng emoji đầy đủ".
#[test]
fn e6f_nhan_dong_cuoi_chi_tu_danh_muc_chung() {
    let cat = read("data/ui/strings.toml");
    assert!(cat.contains("id = \"emoji_inline_more\""));
    assert_eq!(
        cat.matches("Mở bảng emoji đầy đủ").count(),
        1,
        "chữ chỉ có MỘT nguồn (danh mục)"
    );
    for (f, used) in [
        (
            "adapters/windows-tsf/src/emoji_inline.rs",
            "EMOJI_INLINE_MORE",
        ),
        (
            "adapters/linux-ibus/src/engine.c",
            "TV_UI_EMOJI_INLINE_MORE",
        ),
        (
            "adapters/linux-fcitx5/src/engine.cpp",
            "TV_UI_EMOJI_INLINE_MORE",
        ),
        (
            "adapters/macos-imk/Sources/IMKLib/TextVNInputController.swift",
            "UiStrings.emojiInlineMore",
        ),
    ] {
        let src = read(f);
        assert!(src.contains(used), "{f} không dùng nhãn chung {used}");
        // bỏ dòng chú thích: chỉ cấm CHUỖI KÝ TỰ gõ cứng nhãn
        let code: String = src
            .lines()
            .filter(|l| {
                let t = l.trim_start();
                !(t.starts_with("//") || t.starts_with("/*") || t.starts_with('*'))
            })
            .collect::<Vec<_>>()
            .join(
                "
",
            );
        assert!(
            !code.contains("Mở bảng emoji đầy đủ"),
            "{f} tự gõ cứng nhãn (phải lấy từ danh mục)"
        );
    }
}

/// Biên: luật nhận diện dòng mở là MỘT hàm ở session (shortcode rỗng); adapter không tự định nghĩa luật khác.
#[test]
fn e6f_luat_nhan_dien_dong_mo_mot_nguon() {
    let s = read("session/src/emoji.rs");
    assert!(s.contains("pub fn is_more_row("));
    assert!(s.contains("pub const INLINE_EMOJI_MAX: usize = INLINE_MAX - 1;"));
    let tsf = read("adapters/windows-tsf/src/emoji_inline.rs");
    assert!(tsf.contains("textvn_session::emoji::is_more_row"));
}
