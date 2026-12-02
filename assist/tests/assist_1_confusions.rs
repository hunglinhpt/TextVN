// SPDX-License-Identifier: GPL-3.0-or-later
//! ASSIST-1 — Bo kiem thu QA-PNB (Duong / Am / Bien) cho 6 nhom nham lan
//! tieng Viet (`s/x`, `ch/tr`, `d/gi/r`, `hoi/nga`, `l/n`, `ngu canh thanh`)
//! cung gate recall >= 90% & FP = 0 tren corpus that.

use std::fs;
use std::path::Path;

use textvn_assist::rules::vn_confusions;
use textvn_assist::rules::Ctx;
use textvn_assist::syllables::SyllableTones;
use textvn_assist::{check_with, Fix, IssueKind};

fn check_vi(text: &str) -> Vec<textvn_assist::Issue> {
    check_with(text, SyllableTones::builtin())
}

fn suggestions_of(text: &str) -> Vec<String> {
    check_vi(text)
        .into_iter()
        .flat_map(|i| i.suggestions)
        .collect()
}

#[test]
fn qa_pnb_nhom_s_x() {
    // Duong: bat dung va bao toan hoa/thuong
    assert_eq!(suggestions_of("Sự cố vừa sảy ra."), vec!["xảy"]);
    assert_eq!(suggestions_of("Xẵn sàng làm việc thôi."), vec!["Sẵn"]);
    assert_eq!(suggestions_of("Xem sét kỹ văn bản này."), vec!["xét"]);
    assert_eq!(suggestions_of("Tần xuất sử dụng rất cao."), vec!["suất"]);
    assert_eq!(suggestions_of("Bài viết rất xúc tích."), vec!["súc"]);
    assert_eq!(suggestions_of("SỬ LÝ nhanh tình huống."), vec!["XỬ"]);

    // Am: cum tu dung / dong am khong bao gio bi dung
    for clean in [
        "Cô ấy bị sảy chân trên cầu thang.",
        "Bác sĩ khuyên tránh nguy cơ sảy thai.",
        "Sự việc đã xảy ra từ hôm qua.",
        "Chú ấy nói rất sành điệu và sắc sảo.",
        "Xem xét kỹ lưỡng trước khi ký.",
    ] {
        assert!(
            check_vi(clean).is_empty(),
            "khong duoc bao sai (s/x) cau: `{clean}`"
        );
    }
}

#[test]
fn qa_pnb_nhom_ch_tr() {
    // Duong
    assert_eq!(suggestions_of("Trú trọng chất lượng."), vec!["Chú"]);
    assert_eq!(suggestions_of("Đừng chỉ chích người khác."), vec!["trích"]);
    assert_eq!(suggestions_of("Tập chung hoàn thành bài."), vec!["trung"]);
    assert_eq!(suggestions_of("Chiển khai kế hoạch mới."), vec!["Triển"]);
    assert_eq!(
        suggestions_of("Trương trình hội thảo sáng nay."),
        vec!["Chương"]
    );

    // Am
    for clean in [
        "Chính chị ấy đã gửi báo cáo cho phòng ban.",
        "Cả lớp tập trung ôn thi cuối kỳ.",
        "Chú trọng cải thiện hiệu suất làm việc.",
        "Trân trọng cảm ơn quý khách hàng.",
    ] {
        assert!(
            check_vi(clean).is_empty(),
            "khong duoc bao sai (ch/tr) cau: `{clean}`"
        );
    }
}

#[test]
fn qa_pnb_nhom_d_gi_r() {
    // Duong
    assert_eq!(suggestions_of("Cần dải quyết dứt điểm."), vec!["giải"]);
    assert_eq!(suggestions_of("Rủi do luôn tồn tại."), vec!["ro"]);
    assert_eq!(suggestions_of("Phân tích giữ liệu khách hàng."), vec!["dữ"]);
    assert_eq!(suggestions_of("Cách làm rất giản rị."), vec!["dị"]);
    assert_eq!(suggestions_of("Lộ trình rất dễ ràng."), vec!["dàng"]);

    // Am
    for clean in [
        "Dải đất miền Trung trải dài bên bờ biển.",
        "Chúng ta cần giữ nguyên hiện trạng hiện tại.",
        "Gia đình sum họp dịp cuối tuần.",
        "Rõ ràng mọi phương án đều khả thi.",
    ] {
        assert!(
            check_vi(clean).is_empty(),
            "khong duoc bao sai (d/gi/r) cau: `{clean}`"
        );
    }
}

#[test]
fn qa_pnb_nhom_hoi_nga() {
    // Duong
    assert_eq!(
        suggestions_of("Linh cửu được đưa đến nơi yên nghỉ cuối cùng."),
        vec!["cữu"]
    );
    assert_eq!(suggestions_of("Nhân viên lảnh đạo đơn vị."), vec!["lãnh"]);
    assert_eq!(suggestions_of("Rất nhiều kỷ năng thực tế."), vec!["kỹ"]);
    assert_eq!(suggestions_of("Ôn lại kỹ niệm thời sinh viên."), vec!["kỷ"]);
    assert_eq!(suggestions_of("Hãy giữ tinh thần bình tỉnh."), vec!["tĩnh"]);
    assert_eq!(
        suggestions_of("Học sinh cần tĩnh táo khi làm bài."),
        vec!["tỉnh"]
    );

    // Am
    for clean in [
        "Con hổ đang nghỉ ngơi trong khu bảo tồn.",
        "Mẩu chuyện ngắn này rất ý nghĩa.",
        "Giữ gìn kỷ niệm đẹp của cả lớp.",
        "Cô ấy rất tỉnh táo và bình tĩnh.",
        "Cải thiện quy trình và tranh cãi thẳng thắn.",
    ] {
        assert!(
            check_vi(clean).is_empty(),
            "khong duoc bao sai (hoi/nga) cau: `{clean}`"
        );
    }
}

#[test]
fn qa_pnb_nhom_l_n() {
    // Duong
    assert_eq!(suggestions_of("Chúng ta phải lỗ lực hơn."), vec!["nỗ"]);
    assert_eq!(suggestions_of("Lâng cao chất lượng dịch vụ."), vec!["Nâng"]);
    assert_eq!(suggestions_of("Bài viết rất lổi tiếng."), vec!["nổi"]);
    assert_eq!(suggestions_of("Xin nưu ý lịch họp sáng mai."), vec!["lưu"]);
    assert_eq!(suggestions_of("Báo cáo tài niệu quý ba."), vec!["liệu"]);

    // Am
    for clean in [
        "Lỗ hổng bảo mật đã được vá kịp thời.",
        "Các em nhỏ lội nước qua con suối nhỏ.",
        "Sinh viên niên khóa này rất năng động.",
        "Lịch sử và nội dung bài học rất rõ ràng.",
    ] {
        assert!(
            check_vi(clean).is_empty(),
            "khong duoc bao sai (l/n) cau: `{clean}`"
        );
    }
}

#[test]
fn qa_pnb_nhom_ngu_canh_thanh_va_ranh_gioi() {
    // Duong
    assert_eq!(
        suggestions_of("Từ xưa đến giờ đả luôn luôn như vậy rồi."),
        vec!["đã"]
    );
    assert_eq!(
        suggestions_of("Tôi đã bị cơn nóng làm ảnh hường."),
        vec!["hưởng"]
    );
    assert_eq!(
        suggestions_of("Tôi đã tim từ tròng từ điển."),
        vec!["trong"]
    );
    assert_eq!(
        suggestions_of("Cô áy không dám trở lại đó nữa."),
        vec!["ấy"]
    );
    assert_eq!(
        suggestions_of("Một người đàn ông đã mặc một chiếc ảo nỉ màu xanh dương."),
        vec!["áo"]
    );

    // Am: dong am hop le KHONG bi bat
    for clean in [
        "Chúng tôi đi mua một bộ mặc áo dài truyền thống.",
        "Mặc dù trời mưa nhưng buổi lễ vẫn diễn ra.",
        "Thực tế ảo đang thay đổi ngành thiết kế.",
        "Cô ấy cảm thấy áy náy vì đến muộn.",
        "Tròng mắt phải của bệnh nhân bị đỏ nhẹ.",
        "Bài báo đả kích thói quan liêu và đả thông tư tưởng.",
        "Tiền lẻ của các chấu điện vừa được thay mới.",
    ] {
        assert!(
            check_vi(clean).is_empty(),
            "khong duoc bao sai (ngu canh thanh) cau: `{clean}`"
        );
    }

    // Bien: dau cau xen giua, 2 khoang trang, hoac URL che -> bo qua (khong phat DiacriticTypo)
    assert!(check_vi("Tập, chung sống hoà thuận.").is_empty());
    assert!(!check_vi("Tập  chung quanh bàn.")
        .iter()
        .any(|i| i.kind == IssueKind::DiacriticTypo));
    assert!(check_vi("Xem tại https://example.com/tap-chung nha.").is_empty());

    // Kiem tra Fix::Replace khop dung byte span ky tu cua token sai
    let s = "Cô áy đã đến.";
    let iss = check_vi(s);
    assert_eq!(iss.len(), 1);
    assert_eq!(iss[0].kind, IssueKind::DiacriticTypo);
    assert!(matches!(
        iss[0].fix,
        Some(Fix::Replace {
            start: 3,
            end: 5,
            ref text
        }) if text == "ấy"
    ));
}

fn read_ass_lines(rel: &str) -> Vec<(bool, String)> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(rel);
    let txt = fs::read_to_string(&p).unwrap_or_else(|e| panic!("doc {}: {e}", p.display()));
    txt.lines()
        .filter_map(|raw| {
            let line = raw.trim_end();
            let t = line.trim();
            if t.is_empty() || t.starts_with('#') {
                return None;
            }
            let (body, is_soft) = if let Some(rest) = line.strip_prefix("~ ") {
                (rest, true)
            } else {
                (line, false)
            };
            let sentence = body.split('\t').next().unwrap_or("").to_string();
            Some((is_soft, sentence))
        })
        .collect()
}

#[test]
fn gate_corpus_recall_tren_90_phan_tram_va_fp_bang_khong() {
    let dict = SyllableTones::builtin();
    let errs = read_ass_lines("corpus/assist/vi_real_errors.ass");
    let total = errs.len();
    assert!(total >= 45, "corpus errors qua nho: {total}");
    let detected = errs
        .iter()
        .filter(|(_, s)| !check_with(s, dict).is_empty())
        .count();
    let pct = (detected as f64) * 100.0 / (total as f64);
    assert!(
        detected * 100 >= total * 90,
        "ASSIST-1 recall phai >= 90%: {detected}/{total} ({pct:.1}%)"
    );

    // Kiem tra 0 bao dong gia tren tat ca 3 corpus sach (vi_real_clean, vi_tatoeba_clean, en_real_clean)
    // Ghi chu: dong co tien to `~ ` (`is_soft = true`) la cau Tatoeba co the chua loi that;
    // moi dong sach cung (`!is_soft`) bat buoc 0 issue.
    for rel in [
        "corpus/assist/vi_real_clean.ass",
        "corpus/assist/vi_tatoeba_clean.ass",
        "corpus/assist/en_real_clean.ass",
    ] {
        let rows = read_ass_lines(rel);
        for (is_soft, sent) in &rows {
            if *is_soft {
                continue;
            }
            let ctx = Ctx::new_with_dict(sent, true, dict);
            let mut out = Vec::new();
            vn_confusions::check(&ctx, &mut out);
            assert!(
                out.is_empty(),
                "vn_confusions bao dong gia tren `{rel}` cau `{sent}`: {out:?}"
            );
            if rel == "corpus/assist/vi_real_clean.ass" {
                let hard_issues = check_with(sent, dict);
                assert!(
                    hard_issues.is_empty(),
                    "FP cung tren vi_real_clean cau `{sent}`: {hard_issues:?}"
                );
            }
        }
    }
}
