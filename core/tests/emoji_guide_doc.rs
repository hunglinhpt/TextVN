// SPDX-License-Identifier: GPL-3.0-or-later
//! UI-HELP-2 (chủ repo 2026-12-03): tài liệu `docs/EMOJI_GUIDE.md` liệt kê TOÀN BỘ ký hiệu emoji (danh mục CLDR + emoticon
//! ASCII) — nút "Emoji" trong cửa sổ Hướng dẫn 3 OS mở tài liệu này. Một nguồn (G22): tài liệu SINH từ
//! `emoji_catalog::CATALOG` / `EMOTICONS` + nhãn nhóm trong `data/ui/strings.toml`; test này so từng byte với bản đã
//! commit ⇒ đổi danh mục mà quên sinh lại tài liệu = đỏ. Sinh lại: `TEXTVN_REGEN_EMOJI_GUIDE=1 cargo test -p textvn-core
//! --test emoji_guide_doc`.

use std::fmt::Write as _;
use std::path::PathBuf;

use textvn_core::post::emoji_catalog::{vi_display_keywords, CATALOG, EMOTICONS};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Nhãn nhóm (index 1..=7) từ `data/ui/strings.toml` (`emoji_category_labels`) — không chép tay (G22).
fn category_labels() -> Vec<(u8, String)> {
    let toml = std::fs::read_to_string(repo_root().join("data/ui/strings.toml")).unwrap();
    let mut out = Vec::new();
    for block in toml.split("[[string]]") {
        if !block.contains("id = \"emoji_category_labels\"") {
            continue;
        }
        let field = |k: &str| {
            block
                .lines()
                .find_map(|l| l.trim().strip_prefix(k))
                .map(|v| {
                    v.trim()
                        .trim_start_matches('=')
                        .trim()
                        .trim_matches('"')
                        .to_string()
                })
        };
        if let (Some(i), Some(vi)) = (field("index"), field("vi")) {
            out.push((i.parse().unwrap(), vi));
        }
    }
    out.sort();
    out
}

/// Phần từ khoá có dấu: trường `vi` = "<có dấu> <bản bỏ dấu (có thể bỏ từ lặp / bị cắt ngắn)>" ⇒ chỉ giữ nửa có dấu cho dễ
/// đọc. Nửa bỏ dấu bắt đầu ở từ ASCII đầu tiên bằng bản bỏ dấu của TỪ ĐẦU, khi mọi từ từ đó trở đi đều ASCII và nửa đầu có
/// ít nhất một từ có dấu; không tìm được ⇒ giữ nguyên chuỗi.
fn cell(s: &str) -> String {
    s.replace('|', "\\|")
}

fn render() -> String {
    let mut s = String::new();
    let labels = category_labels();
    s.push_str("<!-- Tệp SINH TỰ ĐỘNG từ core/src/post/emoji_catalog.rs — KHÔNG sửa tay. Sinh lại: TEXTVN_REGEN_EMOJI_GUIDE=1 cargo test -p textvn-core --test emoji_guide_doc -->\n\n");
    s.push_str(
        "# Hướng dẫn biểu tượng cảm xúc (emoji) và ký hiệu / TextVN Emoji & symbol guide\n\n",
    );
    let _ = write!(
        s,
        "## VI\n\n\
Biểu tượng cảm xúc (emoji) là các hình nhỏ như 😄 ❤️ 🎉, giúp tin nhắn sinh động hơn, giống như trên điện thoại. \
TextVN có sẵn **{n} biểu tượng**, tìm được bằng tiếng Việt và tiếng Anh, cùng **{m} mặt cười gõ bằng dấu câu** như `:D`. \
Tính năng này không cần mạng, không ghi lại chữ bạn gõ, và tự tắt trong ô mật khẩu, cửa sổ dòng lệnh, địa chỉ web và \
công thức toán.\n\n\
| Cách gõ | Ví dụ | Ghi chú |\n|---|---|---|\n\
| Bảng chọn Emoji | `Ctrl+Alt+E` (macOS: `Control+Option+E`) | Tìm bằng tiếng Việt có/không dấu hoặc tiếng Anh (`cười`, `cuoi`, `fire`); 8 nhóm, nhóm \"Gần đây\" nhớ emoji vừa dùng |\n\
| Gõ tên giữa hai dấu hai chấm | `:smile:` → 😄 · `:fire:` → 🔥 | Gõ dấu `:` đóng là thay ngay — chạy cả khi đang gõ tiếng Việt lẫn tiếng Anh; tên gõ nhanh (shortcode) ở cột thứ hai của bảng dưới |\n\
| Dòng \"Mở bảng emoji đầy đủ…\" | gõ `:` rồi chọn dòng cuối của danh sách (↑ từ mục đầu, hoặc bấm chuột) | Xoá `:từ-khoá` đã gõ và mở Bảng Emoji đầy đủ — danh sách gợi ý có tối đa 8 emoji + dòng này |\n\
| Emoticon ASCII | `:D`, `<3`, `:)` | Gợi ý emoji tương ứng (bảng emoticon bên dưới); giao diện gợi ý đang được nối vào từng hệ điều hành (EMOJI-2b) |\n\n\
## EN\n\n\
TextVN ships **{n} emojis** (CLDR Vietnamese + English catalog) and **{m} ASCII emoticons**. Every emoji feature works \
offline, never records what you type, and turns itself off in password fields, terminals, URLs and math formulas.\n\n\
| How to type | Example | Notes |\n|---|---|---|\n\
| Emoji picker | `Ctrl+Alt+E` (macOS: `Control+Option+E`) | Search in Vietnamese with or without diacritics, or in English (`cười`, `cuoi`, `fire`); 8 groups, \"Recent\" remembers what you used |\n\
| Quick `:shortcode:` | `:smile:` → 😄 · `:fire:` → 🔥 | Typing the closing `:` replaces it right away — works in Telex and EN modes; shortcodes are in the second column below |\n\
| \"Open the full emoji panel…\" row | type `:` then pick the last row of the list (↑ from the first item, or click) | Removes the typed `:keyword` and opens the full Emoji panel — the suggestion list holds up to 8 emoji plus this row |\n\
| ASCII emoticons | `:D`, `<3`, `:)` | Suggests the matching emojis (emoticon table below); the suggestion UI is being wired into each OS (EMOJI-2b) |\n\n",
        n = CATALOG.len(),
        m = EMOTICONS.len()
    );
    s.push_str("## Emoticon ASCII / ASCII emoticons\n\n| Emoticon | Emoji |\n|---|---|\n");
    let mut emo: Vec<_> = EMOTICONS.iter().collect();
    emo.sort_by_key(|(e, _)| *e);
    for (e, glyphs) in emo {
        let _ = writeln!(s, "| `{}` | {} |", cell(e), glyphs.join(" "));
    }
    s.push('\n');
    for (cat, label) in labels.iter().filter(|(c, _)| *c > 0) {
        let entries: Vec<_> = CATALOG.iter().filter(|e| e.category == *cat).collect();
        if entries.is_empty() {
            continue;
        }
        let _ = write!(
            s,
            "## {label} ({})\n\n| Emoji | Shortcode | Từ khoá tiếng Việt / Vietnamese keywords | English keywords |\n|---|---|---|---|\n",
            entries.len()
        );
        for e in entries {
            let _ = writeln!(
                s,
                "| {} | `:{}:` | {} | {} |",
                e.glyph,
                cell(e.shortcode),
                cell(&vi_display_keywords(e.vi)),
                cell(e.en)
            );
        }
        s.push('\n');
    }
    s
}

#[test]
fn emoji_guide_doc_khop_danh_muc() {
    let path = repo_root().join("docs/EMOJI_GUIDE.md");
    let want = render();
    if std::env::var_os("TEXTVN_REGEN_EMOJI_GUIDE").is_some() {
        std::fs::write(&path, &want).unwrap();
    }
    let have = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        have == want,
        "docs/EMOJI_GUIDE.md lệch danh mục emoji — sinh lại: TEXTVN_REGEN_EMOJI_GUIDE=1 cargo test -p textvn-core --test emoji_guide_doc"
    );
}

#[test]
fn emoji_guide_doc_pnb() {
    let doc = render();
    // Dương: đủ mọi emoji của danh mục (mỗi shortcode đúng 1 dòng bảng) + mọi emoticon.
    for e in CATALOG {
        assert!(
            doc.contains(&format!("| `:{}:` |", e.shortcode)),
            "thiếu {}",
            e.shortcode
        );
    }
    let rows = doc
        .lines()
        .filter(|l| {
            l.split(" | ")
                .nth(1)
                .is_some_and(|c| c.starts_with("`:") && c.ends_with(":`"))
        })
        .count();
    assert_eq!(rows, CATALOG.len());
    // Âm: không nhóm 0 "Gần đây" (MRU là của từng máy, không phải danh mục).
    let labels = category_labels();
    assert!(!doc.contains(&format!("## {} (", labels[0].1)));
    // Biên: từ khoá chỉ hiện nửa có dấu; chuỗi không có bản bỏ dấu giữ nguyên.
    assert_eq!(vi_display_keywords("cười vui cuoi vui"), "cười vui");
    assert_eq!(
        vi_display_keywords("xe lăn lối xe lăn xe lan loi"),
        "xe lăn lối xe lăn"
    );
    assert_eq!(vi_display_keywords("100 điểm 100 diem"), "100 điểm");
    assert_eq!(vi_display_keywords("fire lửa"), "fire lửa");
    assert_eq!(vi_display_keywords(""), "");
}
