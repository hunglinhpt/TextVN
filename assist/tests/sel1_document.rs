// SPDX-License-Identifier: GPL-3.0-or-later
//! QA-PNB & ngưỡng hiệu năng cho SEL-1 (`assist::document`).

use std::time::Instant;

use textvn_assist::dict::{Dictionary, NoDictionary};
use textvn_assist::document::{
    check_document, DocumentOptions, DocumentStatus, DOCUMENT_MAX_CHARS,
};
use textvn_assist::syllables::SyllableTones;
use textvn_assist::IssueKind;

struct MockOsDict;

impl Dictionary for MockOsDict {
    fn contains(&self, word: &str) -> bool {
        matches!(word, "Tôi" | "tôi" | "đi" | "học" | "rất" | "vui")
    }
    fn suggest(&self, word: &str, _limit: usize) -> Vec<String> {
        if word == "quẫn" {
            vec!["vui".to_string()]
        } else {
            vec![]
        }
    }
}

#[test]
fn sel1_positive_multi_paragraph_and_partial_apply() {
    let doc = concat!(
        "hôm nay tôi tôi đi học .\n",
        "\n",
        "> trích dẫn câu sai  chính tả.\n",
        "- tôi đi làm rất vui ,\n",
        "1. hôm nay trời đẹp lắm . bạn có đi không?\n"
    );
    let rpt = check_document(
        doc,
        SyllableTones::builtin(),
        &[],
        DocumentOptions::default(),
    );
    assert_eq!(rpt.status, DocumentStatus::Ok);
    assert!(rpt.edits.len() >= 5, "edits: {:?}", rpt.edits);
    assert!(rpt.safe_fix_count() >= 4);

    // Offset phải đồng nhất giữa byte/char/UTF-16 và khớp đúng original.
    for e in &rpt.edits {
        assert_eq!(&doc[e.byte_start..e.byte_end], e.original);
        assert_eq!(e.original.chars().count(), e.char_end - e.char_start);
        let u16: usize = e.original.chars().map(char::len_utf16).sum();
        assert_eq!(u16, e.utf16_end - e.utf16_start);
    }

    // Kiểm tra apply từng phần (chỉ bật mục 0 và 1).
    let mut flags = vec![false; rpt.edits.len()];
    flags[0] = true;
    flags[1] = true;
    let partial = rpt.apply_selected(doc, &flags);
    assert!(partial.starts_with("Hôm nay tôi đi học"));
    assert!(
        partial.contains("sai  chính tả"),
        "mục chưa chọn không bị sửa"
    );

    // Áp hết safe fix.
    let safe = rpt.apply_safe(doc);
    assert!(safe.contains("Hôm nay tôi đi học."));
    assert!(safe.contains("> Trích dẫn câu sai chính tả."));
    assert!(safe.contains("1. Hôm nay trời đẹp lắm. Bạn có đi không?"));
}

#[test]
fn sel1_positive_os_dict_and_personal_corrections_and_apply_all() {
    let doc = "Tôi quẫn lắm nhé , hôm nay tôi chềt mệt.";
    let personal = vec![("nhé".to_string(), "nha".to_string())];
    let rpt = check_document(doc, &MockOsDict, &personal, DocumentOptions::default());
    assert!(rpt.edits.iter().any(|e| e.kind == IssueKind::Spelling));
    assert!(rpt
        .edits
        .iter()
        .any(|e| e.original == "quẫn" && e.replacement.as_deref() == Some("vui")));
    let applied = rpt.apply_all_fixable(doc);
    assert!(applied.contains("vui"));
    assert!(applied.contains("nha,"));
}

#[test]
fn sel1_negative_clean_urls_code_and_options() {
    let clean = concat!(
        "Hôm nay trời rất đẹp, tôi đi học ở Đại học Bách Khoa.\n",
        "\n",
        "Xem tài liệu tại https://example.com/a.b?x=1&y=2 hoặc email test@example.vn.\n",
        "Tên tệp báo cáo: Bao_cao.xlsx và `let x = y + 1; tôi tôi`.\n",
        "\n",
        "```rust\n",
        "fn main() {\n",
        "    let toi_toi = \"tôi tôi đi học .\";\n",
        "}\n",
        "```\n",
        "\n",
        "~~~python\n",
        "print('tôi tôi')\n",
        "~~~\n",
        "// ghi chú code tôi tôi\n"
    );
    let rpt = check_document(clean, &NoDictionary, &[], DocumentOptions::default());
    assert_eq!(rpt.status, DocumentStatus::Ok);
    assert!(
        rpt.edits.is_empty(),
        "văn bản sạch + code + URL phải 0 edits, nhưng có: {:?}",
        rpt.edits
    );

    // D16 auto_capitalize = true -> bỏ L6; fragment_start = true -> bỏ L6 tại offset 0.
    let frag = "bạn khỏe không. hôm nay vui quá.";
    let rpt_frag = check_document(
        frag,
        &NoDictionary,
        &[],
        DocumentOptions {
            fragment_start: true,
            ..Default::default()
        },
    );
    assert_eq!(rpt_frag.edits.len(), 1);
    assert_eq!(rpt_frag.edits[0].original, "h");

    let rpt_cap = check_document(
        frag,
        &NoDictionary,
        &[],
        DocumentOptions {
            auto_capitalize: true,
            ..Default::default()
        },
    );
    assert!(rpt_cap.edits.is_empty());
}

#[test]
fn sel1_boundary_empty_single_max_chars_too_long_emoji_crlf_and_d12() {
    // 0 ký tự & 1 ký tự.
    let empty = check_document("", &NoDictionary, &[], DocumentOptions::default());
    assert_eq!(empty.status, DocumentStatus::Ok);
    assert_eq!(
        (empty.total_chars, empty.total_utf16, empty.edits.len()),
        (0, 0, 0)
    );

    let one = check_document("a", &NoDictionary, &[], DocumentOptions::default());
    assert_eq!(one.status, DocumentStatus::Ok);
    assert_eq!((one.total_chars, one.total_utf16), (1, 1));

    // Đúng trần vs vượt trần.
    let exactly_cap = "a".repeat(100);
    let ok = check_document(
        &exactly_cap,
        &NoDictionary,
        &[],
        DocumentOptions {
            max_chars: 100,
            ..Default::default()
        },
    );
    assert_eq!(ok.status, DocumentStatus::Ok);
    let over = check_document(
        &"a".repeat(101),
        &NoDictionary,
        &[],
        DocumentOptions {
            max_chars: 100,
            ..Default::default()
        },
    );
    assert_eq!(over.status, DocumentStatus::TooLong);
    assert_eq!(over.total_chars, 101);
    assert!(over.edits.is_empty());
    assert_eq!(DOCUMENT_MAX_CHARS, 200_000);

    // Emoji 4 byte (2 UTF-16 code units) + CRLF giữ nguyên chính xác.
    let crlf = "🚀🎉 Tôi tôi đi học .\r\nhôm nay   trời đẹp.";
    let rpt = check_document(crlf, &NoDictionary, &[], DocumentOptions::default());
    let fixed = rpt.apply_safe(crlf);
    assert_eq!(fixed, "🚀🎉 Tôi đi học.\r\nHôm nay trời đẹp.");
    // '🚀' (2 UTF-16) + '🎉' (2 UTF-16) + ' ' (1 UTF-16) => offset đầu tiên ≥ 5.
    assert!(rpt.edits[0].utf16_start >= 5 && rpt.edits[0].byte_start >= 9);

    // D12 fail-safe: apply lên văn bản đã bị chỉnh sửa lệch => không áp nhầm.
    let tampered = "XX Tôi tôi đi học .";
    assert_eq!(rpt.apply_safe(tampered), tampered);

    // fragment_start với khoảng trắng/xuống dòng dẫn đầu (P1-review #1):
    // chỉ bỏ viết hoa đầu câu cho đoạn văn xuôi ĐẦU TIÊN, câu kế vẫn kiểm tra.
    let lead_spaces = "  đi học vui.";
    let r_frag = check_document(
        lead_spaces,
        &NoDictionary,
        &[],
        DocumentOptions {
            fragment_start: true,
            ..Default::default()
        },
    );
    assert!(
        !r_frag
            .edits
            .iter()
            .any(|e| e.kind == IssueKind::LowercaseSentenceStart),
        "fragment_start must suppress LowercaseSentenceStart after leading spaces: {:?}",
        r_frag.edits
    );
    let r_full = check_document(lead_spaces, &NoDictionary, &[], DocumentOptions::default());
    assert_eq!(r_full.apply_safe(lead_spaces), "  Đi học vui.");

    let lead_newlines = "\n\n  đi học vui. hôm nay trời đẹp.";
    let r_nl = check_document(
        lead_newlines,
        &NoDictionary,
        &[],
        DocumentOptions {
            fragment_start: true,
            ..Default::default()
        },
    );
    assert_eq!(
        r_nl.apply_safe(lead_newlines),
        "\n\n  đi học vui. Hôm nay trời đẹp."
    );
}

#[test]
fn sel1_long_single_paragraph_over_chunk_limit_is_linear_and_non_overlapping() {
    let sentence = "Tôi đi học ở trường và làm việc rất vui vẻ mỗi ngày, không có gì sai cả. ";
    let mut para = sentence.repeat(40); // ~2920 ký tự một đoạn không xuống dòng
    para.push_str("tôi tôi đi học .");
    let rpt = check_document(
        &para,
        SyllableTones::builtin(),
        &[],
        DocumentOptions::default(),
    );
    assert_eq!(rpt.status, DocumentStatus::Ok);
    for w in rpt.edits.windows(2) {
        assert!(w[0].byte_end <= w[1].byte_start, "edits overlapped");
    }
    let fixed = rpt.apply_safe(&para);
    assert!(fixed.ends_with("Tôi đi học."));
}

#[test]
fn sel1_perf_10k_chars_under_50ms_in_release() {
    let block = concat!(
        "Hôm nay trời đẹp lắm, tôi tôi đi học ở trường Đại học Bách Khoa.\n",
        "Báo cáo xem tại https://example.com/a.b và kiểm tra kỹ trước khi gửi .\n",
        "Chúng tôi cũng rất vui khi được gặp lại bạn trong buổi họp sáng nay.\n"
    );
    let mut doc = String::with_capacity(11_000);
    while doc.chars().count() < 10_000 {
        doc.push_str(block);
    }
    let dict = SyllableTones::builtin();
    // Làm nóng OnceLock từ điển trước khi đo.
    let _ = check_document("Hôm nay trời đẹp.", dict, &[], DocumentOptions::default());
    let t0 = Instant::now();
    let rpt = check_document(&doc, dict, &[], DocumentOptions::default());
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1_000.0;
    assert_eq!(rpt.status, DocumentStatus::Ok);
    assert!(!rpt.edits.is_empty());
    #[cfg(not(debug_assertions))]
    assert!(
        elapsed_ms <= 50.0,
        "SEL-1 10k chars took {elapsed_ms:.2} ms > 50 ms budget"
    );
    let _ = elapsed_ms;
}
