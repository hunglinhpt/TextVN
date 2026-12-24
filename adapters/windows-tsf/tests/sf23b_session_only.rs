// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-23b — TSF chỉ còn một đường gõ: `textvn-session` (mã cũ + bóng SF-SO đã gỡ). Khoá bốn hợp đồng:
//! - **E129**: mọi sự kiện session (phím xuống/nhả, modifier, timer, hành động Trợ lý) lấy `now_ms` từ MỘT đồng hồ
//!   đơn điệu (`TsfShared::now_ms`, gốc = lúc dựng TIP). Trước đây phím xuống/timer dùng giờ hệ thống (UNIX ms) còn
//!   phím nhả dùng `Instant` ⇒ session so mốc chéo hai gốc (debounce phím chuyển, hạn hoàn tác).
//! - **E130** (G19): dữ liệu học của engine TRONG session được drain lên khay mỗi 20 phím chữ/Backspace (trước SF-23b
//!   chỉ mã cũ drain engine riêng của luồng ⇒ từ 0.2.100 Windows học mà không lưu).
//! - **E131** (R17): session là máy trạng thái Ctrl+Shift / Ctrl tap DUY NHẤT và nghe cả key trace sink (ở app
//!   TSF-aware phím tắt đổi bố cục của Windows nuốt Shift trước key sink); Ctrl+Shift+Space (preserved key) báo session.
//! - Không còn công tắc `TEXTVN_SESSION_LEGACY` / `TEXTVN_SESSION_SHADOW` / `TEXTVN_SESSION_DRIVE` trong mã.

#![cfg(windows)]

const EDIT_SESSION: &str = include_str!("../src/edit_session.rs");
const KEY_EVENT: &str = include_str!("../src/key_event.rs");
const DRIVE: &str = include_str!("../src/drive.rs");
const TIP: &str = include_str!("../src/tip.rs");
const LIB: &str = include_str!("../src/lib.rs");

/// Phần mã của một dòng (bỏ chú thích `//`).
fn code(line: &str) -> &str {
    line.split("//").next().unwrap_or("")
}

#[test]
fn e129_now_ms_la_dong_ho_don_dieu_tu_luc_dung_tip() {
    let ipc = textvn_win_tsf::ipc_client::IpcClient::global("sf23b-session-only.test.exe");
    let thread =
        textvn_win_tsf::ThreadState::new("sf23b-session-only.test.exe", 0).expect("engine");
    let shared = textvn_win_tsf::edit_session::TsfShared::new(0, ipc, thread);
    let a = shared.now_ms();
    let b = shared.now_ms();
    assert!(b >= a, "đồng hồ phải đơn điệu: {a} → {b}");
    // Gốc = lúc dựng TIP (không phải UNIX epoch ~1.8e12 ms) — mọi sự kiện session cùng một gốc.
    assert!(
        a < 60_000,
        "now_ms phải tính từ lúc dựng TIP, không phải giờ hệ thống: {a}"
    );
}

#[test]
fn e129_moi_su_kien_session_dung_mot_dong_ho() {
    for (name, src) in [
        ("edit_session.rs", EDIT_SESSION),
        ("key_event.rs", KEY_EVENT),
    ] {
        for (i, line) in src.lines().enumerate() {
            let c = code(line);
            assert!(
                !c.contains("SystemTime") && !c.contains("UNIX_EPOCH"),
                "{name}:{} — giờ hệ thống không được làm `now_ms` của session (E129)",
                i + 1
            );
            if let Some(rest) = c.trim_start().strip_prefix("now_ms:") {
                let v = rest.trim().trim_end_matches(',');
                // `self.now_ms()` = chính `TsfShared::now_ms` (chỉ kiểu này trong tệp có hàm đó).
                assert!(
                    v == "shared.now_ms()"
                        || v == "self.shared.now_ms()"
                        || v == "0"
                        || (name == "edit_session.rs" && v == "self.now_ms()"),
                    "{name}:{} — `now_ms` của sự kiện session phải từ `TsfShared::now_ms()` (E129): {v}",
                    i + 1
                );
            }
        }
    }
}

#[test]
fn e130_phim_qua_session_drain_ho_so_hoc_len_khay() {
    // Đường phím (DriveKeySession) gọi drain sau khi áp kế hoạch thành công…
    assert!(EDIT_SESSION.contains("drive_style_drain(shared, self.vk, self.ch, self.mods);"));
    // …drain engine TRONG session (không phải engine riêng của luồng) và gửi lên khay theo nhịp R2-120h.
    let body = &EDIT_SESSION[EDIT_SESSION
        .find("fn drive_style_drain(")
        .expect("thiếu drive_style_drain (E130)")..];
    let body = &body[..body.find("\n}\n").expect("cuối hàm")];
    assert!(body.contains("counts_for_style_drain(vk, ch, mods)"));
    assert!(body.contains("style_drain_due(shared.style_key_counter.get())"));
    assert!(body.contains(".drive") && body.contains("d.style_drain_json()"));
    assert!(body.contains("send_style_update_async(json)"));
    assert!(
        !body.contains("thread"),
        "E130: không drain engine riêng của luồng (mã cũ)"
    );
    assert!(DRIVE.contains("h.engine_mut().style_drain_json()"));
}

#[test]
fn sf23b_khong_con_cong_tac_ma_cu_hay_bong() {
    for (name, src) in [
        ("edit_session.rs", EDIT_SESSION),
        ("key_event.rs", KEY_EVENT),
        ("drive.rs", DRIVE),
        ("tip.rs", TIP),
        ("lib.rs", LIB),
    ] {
        for (i, line) in src.lines().enumerate() {
            let c = code(line);
            for bad in [
                "TEXTVN_SESSION_LEGACY",
                "TEXTVN_SESSION_SHADOW",
                "TEXTVN_SESSION_DRIVE",
                "engine_shadow",
                "shadow_session",
                "KeyEditSession",
                "drive_on()",
            ] {
                assert!(
                    !c.contains(bad),
                    "{name}:{} — còn `{bad}` (SF-23b: session là đường gõ duy nhất)",
                    i + 1
                );
            }
        }
    }
    assert!(
        EDIT_SESSION.contains("pub drive: RefCell<crate::drive::Drive>,"),
        "session luôn có (không `Option`)"
    );
}

/// Thân hàm `fn <name>(` trong `src` (tới `}` đầu tiên ở cột 0).
fn fn_body<'a>(src: &'a str, name: &str) -> &'a str {
    let start = src
        .find(&format!("fn {name}("))
        .unwrap_or_else(|| panic!("thiếu fn {name}"));
    let body = &src[start..];
    &body[..body.find("\n}\n").expect("cuối hàm")]
}

#[test]
fn e131_session_la_may_trang_thai_ctrl_shift_duy_nhat_ke_ca_key_trace() {
    // Key trace sink (thấy Shift khi Windows nuốt nó trước key sink — R17) và key sink cùng gọi `observe_key_down`…
    let trace = fn_body(KEY_EVENT, "OnKeyTraceDown");
    assert!(trace.contains("observe_key_down(&self.shared, vk, active_modifiers())"));
    // …và hàm đó đưa phím modifier tới SESSION (không còn máy trạng thái riêng của adapter).
    let observe = fn_body(KEY_EVENT, "observe_key_down");
    assert!(observe.contains("is_modifier_vk(vk)"));
    assert!(observe.contains("SessionEvent::KeyDown"));
    assert!(!KEY_EVENT.contains("modifier_toggle") && !EDIT_SESSION.contains("modifier_toggle"));
    assert!(!TIP.contains("modifier_toggle"));
    // Ctrl+Shift+Space (preserved key): session nhận hợp âm ⇒ huỷ Ctrl+Shift đang chờ (không toggle lần hai khi nhả).
    let chord = fn_body(KEY_EVENT, "session_note_toggle_chord");
    assert!(
        chord.contains("toggle::VK_SPACE")
            && chord.contains("MOD_CTRL | textvn_session::toggle::MOD_SHIFT")
    );
    assert!(KEY_EVENT.contains("session_note_toggle_chord(&self.shared);"));
}

#[test]
fn e129_now_ms_tang_theo_thoi_gian_that_khong_nhay() {
    let ipc = textvn_win_tsf::ipc_client::IpcClient::global("sf23b-clock.test.exe");
    let thread = textvn_win_tsf::ThreadState::new("sf23b-clock.test.exe", 0).expect("engine");
    let shared = textvn_win_tsf::edit_session::TsfShared::new(0, ipc, thread);
    let a = shared.now_ms();
    std::thread::sleep(std::time::Duration::from_millis(60));
    let b = shared.now_ms();
    // Biên dưới: debounce 250 ms / Ctrl tap 400 ms / hoàn tác 5 s đo đúng chỉ khi đồng hồ chạy theo thời gian thật.
    assert!(b - a >= 50, "đồng hồ phải tăng ~60 ms: {a} → {b}");
    // Biên trên: không nhảy (đồng hồ đơn điệu, không theo giờ hệ thống bị chỉnh).
    assert!(b - a < 10_000, "đồng hồ nhảy bất thường: {a} → {b}");
}
