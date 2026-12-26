// SPDX-License-Identifier: GPL-3.0-or-later
//! E159 — tài liệu tính năng phải có ảnh giao diện thật (chủ repo 2026-12-05: "README hay hướng dẫn sử dụng
//! đều phải có hình ảnh đi kèm"). Ảnh sinh bằng `scripts/doc-images.ps1` vào `docs/images/`.
//!
//! Dương: README (mỗi nửa VI/EN), hướng dẫn sử dụng, hướng dẫn doanh nghiệp có đủ ảnh; mọi ảnh trỏ tới đều
//! có thật. 1:1: nửa VI và nửa EN của README dùng CÙNG bộ ảnh. Âm: ảnh trong `docs/images/` không ai dùng
//! (ảnh cũ bị bỏ quên) ⇒ đỏ; đường dẫn hỏng ⇒ đỏ. Biên: ảnh ≤ 300 KB (README tải nhanh).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

/// Đường dẫn ảnh cục bộ trong markdown: `<img src="…">` và `![…](…)`; bỏ ảnh web (`http…`).
fn image_refs(md: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = md;
    while let Some(i) = rest.find("<img src=\"") {
        let s = &rest[i + 10..];
        let Some(j) = s.find('"') else { break };
        out.push(s[..j].to_string());
        rest = &s[j..];
    }
    let mut rest = md;
    while let Some(i) = rest.find("](") {
        let s = &rest[i + 2..];
        let Some(j) = s.find(')') else { break };
        let target = &s[..j];
        let is_img = rest[..i]
            .rfind("![")
            .is_some_and(|k| !rest[k..i].contains(']'));
        if is_img {
            out.push(target.to_string());
        }
        rest = &s[j..];
    }
    out.retain(|p| !p.starts_with("http"));
    out
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn resolve(doc: &str, img: &str) -> PathBuf {
    root().join(doc).parent().unwrap().join(img)
}

/// (tài liệu, số ảnh tối thiểu)
const DOCS: &[(&str, usize)] = &[
    ("README.md", 12),
    ("docs/user-guide.md", 8),
    ("docs/enterprise-deployment.md", 2),
];

#[test]
fn e159_tai_lieu_co_anh_va_anh_ton_tai() {
    for (doc, min) in DOCS {
        let md = read(doc);
        let refs = image_refs(&md);
        assert!(
            refs.len() >= *min,
            "{doc}: cần ≥ {min} ảnh giao diện, có {}",
            refs.len()
        );
        for r in &refs {
            assert!(resolve(doc, r).is_file(), "{doc}: ảnh không tồn tại: {r}");
        }
    }
}

#[test]
fn e159_readme_vi_en_cung_bo_anh() {
    let md = read("README.md");
    let split = md.find("\n# English\n").expect("README có mục # English");
    let vi: Vec<String> = image_refs(&md[..split]);
    let en: Vec<String> = image_refs(&md[split..]);
    assert!(!vi.is_empty(), "README VI không có ảnh");
    assert_eq!(vi, en, "README VI và EN phải dùng cùng bộ ảnh, cùng thứ tự");
}

#[test]
fn e159_khong_anh_thua_va_khong_qua_nang() {
    let dir = root().join("docs/images");
    let mut used = BTreeSet::new();
    for (doc, _) in DOCS {
        for r in image_refs(&read(doc)) {
            used.insert(resolve(doc, &r).canonicalize().unwrap());
        }
    }
    let mut n = 0;
    for e in std::fs::read_dir(&dir).expect("docs/images") {
        let p = e.unwrap().path();
        n += 1;
        let size = std::fs::metadata(&p).unwrap().len();
        assert!(size <= 300 * 1024, "{}: {size} byte > 300 KB", p.display());
        assert!(
            used.contains(&p.canonicalize().unwrap()),
            "{}: không tài liệu nào dùng (ảnh cũ?)",
            p.display()
        );
    }
    assert!(n > 0);
}

#[test]
fn e159_bo_doc_duong_dan_anh() {
    let md =
        "a <img src=\"images/x.png\" width=\"10\" alt=\"x\"> b ![y](images/y.png) [link](z.md) \
              ![w](https://example.com/w.png)";
    assert_eq!(image_refs(md), vec!["images/x.png", "images/y.png"]);
    assert!(image_refs("không có ảnh").is_empty());
}

/// E247 — ba nút tải trong README cùng cỡ ảnh, cùng chiều cao hiển thị, cùng nằm trong repo.
#[test]
fn e247_nut_tai_cung_co() {
    let size = |name: &str| {
        let b = std::fs::read(root().join("docs/images").join(name)).expect(name);
        // PNG: rộng và cao là 8 byte đầu của khối IHDR.
        b[16..24].to_vec()
    };
    let names = ["windows", "macos", "linux"].map(|os| format!("nut-tai-{os}.png"));
    assert_eq!(size(&names[0]), size(&names[1]));
    assert_eq!(size(&names[1]), size(&names[2]));
    let readme = read("README.md");
    for name in &names {
        let tag = format!("<img src=\"docs/images/{name}\" height=\"60\"");
        assert_eq!(
            readme.matches(&tag).count(),
            2,
            "{name}: cần đúng 1 nút ở mỗi ngôn ngữ"
        );
    }
    assert!(
        !readme.contains("get.microsoft.com/images"),
        "không trộn huy hiệu ngoài"
    );
}
