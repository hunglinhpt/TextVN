// SPDX-License-Identifier: GPL-3.0-or-later
//! WL-1 — áp lệnh session lên input-method-v2 (thuần): đơn vị byte UTF-8, thứ tự lô, Commit trước ForwardKey.

use textvn_session::{SessionCommand, TimerId};
use textvn_wayland_im::apply::{utf16_to_byte, Applier, ImRequest};

fn pre(text: &str, cursor: u16) -> SessionCommand {
    SessionCommand::SetPreedit {
        text: text.to_string(),
        cursor,
    }
}

fn commit(text: &str) -> SessionCommand {
    SessionCommand::Commit {
        text: text.to_string(),
    }
}

#[test]
fn wl1_caret_utf16_doi_sang_byte_utf8() {
    assert_eq!(utf16_to_byte("tiếng", 0), 0);
    assert_eq!(utf16_to_byte("tiếng", 3), "tiế".len());
    assert_eq!(utf16_to_byte("tiếng", 5), "tiếng".len());
    assert_eq!(
        utf16_to_byte("tiếng", 99),
        "tiếng".len(),
        "vượt cuối ⇒ cuối chuỗi"
    );
    // Ký tự ngoài BMP chiếm 2 đơn vị UTF-16 nhưng 4 byte UTF-8.
    assert_eq!(utf16_to_byte("a😀b", 3), "a😀".len());
}

#[test]
fn wl1_preedit_byte_offset_va_commit_cuoi_lo() {
    let mut a = Applier::new();
    let out = a.apply(&[pre("tiế", 3), SessionCommand::EatKey]);
    assert_eq!(
        out,
        vec![
            ImRequest::SetPreedit {
                text: "tiế".into(),
                cursor_begin: "tiế".len() as i32,
                cursor_end: "tiế".len() as i32,
            },
            ImRequest::Commit,
        ]
    );
}

#[test]
fn wl1_ranh_gioi_commit_chu_roi_moi_forward_phim() {
    let mut a = Applier::new();
    a.apply(&[pre("việt", 4), SessionCommand::EatKey]);
    // Space: session chốt từ, ẩn preedit, forward phím gốc (BoundaryPolicy::ForwardKey của Linux).
    let out = a.apply(&[commit("việt"), pre("", 0), SessionCommand::ForwardKey]);
    assert_eq!(
        out,
        vec![
            ImRequest::CommitString("việt".into()),
            ImRequest::SetPreedit {
                text: String::new(),
                cursor_begin: 0,
                cursor_end: 0,
            },
            ImRequest::Commit,
            ImRequest::ForwardKey,
        ],
        "app phải nhận chữ đã chốt TRƯỚC phím gốc (R2-165)"
    );
}

#[test]
fn wl1_xoa_truoc_caret_doi_ky_tu_sang_byte_theo_van_ban_da_biet() {
    let mut a = Applier::new();
    a.apply(&[commit("xin chào")]);
    // Không có surrounding text: dùng đuôi chữ chính adapter đã commit ("ào" = 1 + 2 byte... "à" 2 byte).
    let out = a.apply(&[SessionCommand::DeleteBefore { chars: 2 }, commit("ao")]);
    assert_eq!(
        out[0],
        ImRequest::DeleteSurrounding {
            before: "ào".len() as u32,
            after: 0
        }
    );
    // Client có surrounding text ⇒ ưu tiên văn bản thật của client (cursor đo bằng byte).
    let mut b = Applier::new();
    b.set_surrounding("Đường dài", "Đường".len() as u32);
    let out = b.apply(&[SessionCommand::DeleteBefore { chars: 1 }]);
    assert_eq!(
        out,
        vec![
            ImRequest::DeleteSurrounding {
                before: "g".len() as u32,
                after: 0
            },
            ImRequest::Commit
        ]
    );
    let out = b.apply(&[SessionCommand::DeleteBefore { chars: 4 }]);
    assert_eq!(
        out[0],
        ImRequest::DeleteSurrounding {
            before: "Đườn".len() as u32,
            after: 0
        }
    );
}

#[test]
fn wl1_xoa_khi_khong_biet_van_ban_thi_khong_gui_gi() {
    let mut a = Applier::new();
    assert!(
        a.apply(&[SessionCommand::DeleteBefore { chars: 3 }])
            .is_empty(),
        "không đoán mò số byte"
    );
}

#[test]
fn wl1_thu_hoi_preedit_va_lenh_khong_doi_van_ban() {
    let mut a = Applier::new();
    assert!(
        a.apply(&[SessionCommand::RetractPreedit]).is_empty(),
        "không có preedit ⇒ không gửi"
    );
    a.apply(&[pre("a", 1)]);
    assert_eq!(
        a.apply(&[SessionCommand::RetractPreedit]),
        vec![
            ImRequest::SetPreedit {
                text: String::new(),
                cursor_begin: 0,
                cursor_end: 0
            },
            ImRequest::Commit
        ]
    );
    // Phím bị ăn / chữ mờ / timer: không có Commit (không đổi văn bản).
    let out = a.apply(&[
        SessionCommand::EatKey,
        SessionCommand::Ghost { text: "ng".into() },
        SessionCommand::TimerStart {
            id: TimerId(7),
            ms: 1000,
        },
    ]);
    assert_eq!(
        out,
        vec![ImRequest::TimerStart {
            id: TimerId(7),
            ms: 1000
        }]
    );
}

#[test]
fn wl2_bao_cao_tro_ly_va_che_do_den_khay() {
    // WL-2: trước đây `SessionCommand::Ipc` / `ModeIndicator` bị bỏ (`_ => {}`) ⇒ khay Wayland không biết chế độ
    // đổi bằng phím tắt và không nhận báo cáo Trợ lý.
    let report = textvn_ipc::Message::AssistReport {
        issues: Vec::new(),
        auto_fixed: 1,
    };
    let mut a = Applier::new();
    let out = a.apply(&[
        SessionCommand::ModeIndicator { vi_on: false },
        SessionCommand::Ipc(report.clone()),
        SessionCommand::EatKey,
    ]);
    assert_eq!(out, vec![ImRequest::Mode(false), ImRequest::Ipc(report)]);
}

#[test]
fn e173_wayland_caret_left_after_commit_and_open_browser() {
    let mut a = Applier::new();
    let out = a.apply(&[
        SessionCommand::Commit {
            text: "\\frac{}{}".into(),
        },
        SessionCommand::CaretLeft { n: 3 },
        SessionCommand::EatKey,
    ]);
    assert_eq!(
        out,
        vec![
            ImRequest::CommitString("\\frac{}{}".into()),
            ImRequest::Commit,
            ImRequest::CaretLeft(3),
        ],
        "Commit phải đứng trước CaretLeft để compositor áp văn bản trước khi dịch caret"
    );

    // Biên: n = 0 không phát CaretLeft.
    let zero = a.apply(&[SessionCommand::CaretLeft { n: 0 }]);
    assert!(zero.is_empty());

    // Mở Bảng Emoji đầy đủ.
    let open = a.apply(&[SessionCommand::EmojiOpenBrowser]);
    assert_eq!(open, vec![ImRequest::EmojiOpenBrowser]);
}
