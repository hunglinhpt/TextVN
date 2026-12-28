// SPDX-License-Identifier: GPL-3.0-or-later
//! WL-1 — áp chuỗi [`SessionCommand`] của `textvn-session` lên giao thức `zwp_input_method_v2`.
//!
//! Thuần (không Wayland, chạy test trên mọi OS). Adapter KHÔNG suy luận nghiệp vụ (G22, SF-8): mọi quyết định
//! gõ/commit/xoá/ăn phím đến từ session; ở đây chỉ đổi đơn vị và thứ tự theo luật giao thức:
//! - `set_preedit_string(text, cursor_begin, cursor_end)` đo bằng **byte UTF-8** (session cho caret theo
//!   UTF-16 như TSF/IMK);
//! - `delete_surrounding_text(before, after)` đo bằng **byte UTF-8** (session cho số ký tự) — đổi theo văn bản
//!   trước caret: surrounding text của client nếu có, không thì đuôi chữ chính adapter đã commit;
//! - các request được gom và áp nguyên khối ở `commit(serial)` (thứ tự của compositor: xoá → commit chữ →
//!   preedit), nên một sự kiện của session = một lô kết thúc bằng [`ImRequest::Commit`].

use textvn_session::{SessionCommand, TimerId};

/// Đuôi văn bản trước caret adapter tự nhớ (ký tự) khi client không gửi surrounding text.
pub const TAIL_MAX_CHARS: usize = 256;

/// Một request input-method-v2 (hoặc việc phụ của adapter) cần gửi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImRequest {
    /// `delete_surrounding_text(before_length, after_length)` — byte UTF-8.
    DeleteSurrounding {
        /// Số byte trước caret.
        before: u32,
        /// Số byte sau caret.
        after: u32,
    },
    /// `commit_string(text)`.
    CommitString(String),
    /// `set_preedit_string(text, cursor_begin, cursor_end)` — byte UTF-8; chuỗi rỗng = ẩn preedit.
    SetPreedit {
        /// Nội dung preedit.
        text: String,
        /// Đầu caret (byte).
        cursor_begin: i32,
        /// Cuối caret (byte).
        cursor_end: i32,
    },
    /// `commit(serial)` — áp lô request ở trên.
    Commit,
    /// Phát lại phím hiện tại cho app qua `zwp_virtual_keyboard_v1` (phím không bị ăn).
    ForwardKey,
    /// Adapter hẹn timer (calloop/poll) rồi đưa `SessionEvent::Timer` lại cho session.
    TimerStart {
        /// Định danh timer của session.
        id: TimerId,
        /// Thời lượng (ms).
        ms: u32,
    },
    /// Huỷ timer.
    TimerCancel {
        /// Định danh timer của session.
        id: TimerId,
    },
    /// WL-2: message cho khay (vd. `AssistReport`) — gửi qua socket IPC nếu đang nối.
    Ipc(textvn_ipc::Message),
    /// WL-2: chế độ Việt/Anh vừa đổi trong session (phím tắt) — lưu `state.json` + báo khay như IBus/Fcitx5.
    Mode(bool),
    /// E173: dịch caret sang trái sau khi commit mẫu Math (`SessionCommand::CaretLeft`).
    CaretLeft(u16),
    /// E173: mở Bảng Emoji đầy đủ (`SessionCommand::EmojiOpenBrowser` từ dòng cuối bảng `:`).
    EmojiOpenBrowser,
    /// MATH-4 (G8/G22): Smart Formula Paste (`Ctrl+Alt+V`) — kiểm cờ bảo mật clipboard Wayland,
    /// chuyển đổi qua `Session::smart_paste_convert` rồi commit.
    MathSmartPaste,
}

/// Trạng thái áp lệnh của một ô nhập (focus).
#[derive(Debug, Clone, Default)]
pub struct Applier {
    /// Surrounding text gần nhất của client: phần TRƯỚC caret.
    surrounding_before: Option<String>,
    /// Đuôi chữ adapter đã commit trong ô này (dùng khi client không có surrounding text).
    tail: String,
    /// Preedit đang hiện (để đổi `RetractPreedit` và để biết có cần ẩn).
    preedit_visible: bool,
}

/// Byte UTF-8 của `n` ký tự cuối `s` (hoặc cả `s` nếu ngắn hơn).
fn tail_bytes(s: &str, n: usize) -> usize {
    s.char_indices()
        .rev()
        .nth(n.saturating_sub(1))
        .map_or(if n == 0 { 0 } else { s.len() }, |(i, _)| s.len() - i)
}

/// Caret UTF-16 → offset byte UTF-8 trong `text` (vượt cuối ⇒ cuối chuỗi).
#[must_use]
pub fn utf16_to_byte(text: &str, cursor_utf16: u16) -> usize {
    let mut u16s = 0usize;
    for (i, c) in text.char_indices() {
        if u16s >= usize::from(cursor_utf16) {
            return i;
        }
        u16s += c.len_utf16();
    }
    text.len()
}

impl Applier {
    /// Ô mới (focus in).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Đang hiện preedit (chữ đang soạn) trong ô.
    #[must_use]
    pub fn preedit_visible(&self) -> bool {
        self.preedit_visible
    }

    /// Client gửi `surrounding_text(text, cursor, anchor)` (cursor = byte).
    pub fn set_surrounding(&mut self, text: &str, cursor: u32) {
        let cut = (cursor as usize).min(text.len());
        let cut = (0..=cut)
            .rev()
            .find(|&i| text.is_char_boundary(i))
            .unwrap_or(0);
        self.surrounding_before = Some(text[..cut].to_string());
    }

    /// SF-22: chữ TRƯỚC caret client vừa báo (nền mô hình chữ trước caret do session giữ); `None` = chưa báo.
    #[must_use]
    pub fn surrounding_before(&self) -> Option<&str> {
        self.surrounding_before.as_deref()
    }

    fn before_text(&self) -> &str {
        self.surrounding_before.as_deref().unwrap_or(&self.tail)
    }

    fn remember_commit(&mut self, text: &str) {
        if let Some(s) = self.surrounding_before.as_mut() {
            s.push_str(text);
        }
        self.tail.push_str(text);
        let extra = self.tail.chars().count().saturating_sub(TAIL_MAX_CHARS);
        if extra > 0 {
            let cut = self
                .tail
                .char_indices()
                .nth(extra)
                .map_or(self.tail.len(), |(i, _)| i);
            self.tail.drain(..cut);
        }
    }

    fn forget_before(&mut self, bytes: usize) {
        for s in [self.surrounding_before.as_mut(), Some(&mut self.tail)]
            .into_iter()
            .flatten()
        {
            let keep = s.len().saturating_sub(bytes);
            let keep = (0..=keep)
                .rev()
                .find(|&i| s.is_char_boundary(i))
                .unwrap_or(0);
            s.truncate(keep);
        }
    }

    /// Đổi lệnh của MỘT sự kiện session thành request. Có thay đổi văn bản ⇒ lô kết thúc bằng `Commit`.
    pub fn apply(&mut self, cmds: &[SessionCommand]) -> Vec<ImRequest> {
        let mut out = Vec::new();
        let mut dirty = false;
        for cmd in cmds {
            match cmd {
                SessionCommand::DeleteBefore { chars } => {
                    let bytes = tail_bytes(self.before_text(), usize::from(*chars));
                    if bytes > 0 {
                        out.push(ImRequest::DeleteSurrounding {
                            before: bytes as u32,
                            after: 0,
                        });
                        self.forget_before(bytes);
                        dirty = true;
                    }
                }
                SessionCommand::Commit { text } => {
                    out.push(ImRequest::CommitString(text.clone()));
                    self.remember_commit(text);
                    dirty = true;
                }
                SessionCommand::SetPreedit { text, cursor } => {
                    let b = utf16_to_byte(text, *cursor) as i32;
                    out.push(ImRequest::SetPreedit {
                        text: text.clone(),
                        cursor_begin: b,
                        cursor_end: b,
                    });
                    self.preedit_visible = !text.is_empty();
                    dirty = true;
                }
                SessionCommand::RetractPreedit => {
                    if self.preedit_visible {
                        out.push(ImRequest::SetPreedit {
                            text: String::new(),
                            cursor_begin: 0,
                            cursor_end: 0,
                        });
                        self.preedit_visible = false;
                        dirty = true;
                    }
                }
                SessionCommand::ForwardKey => out.push(ImRequest::ForwardKey),
                SessionCommand::TimerStart { id, ms } => {
                    out.push(ImRequest::TimerStart { id: *id, ms: *ms })
                }
                SessionCommand::TimerCancel { id } => out.push(ImRequest::TimerCancel { id: *id }),
                // WL-2: khay nhận báo cáo Trợ lý / chế độ như IBus/Fcitx5.
                SessionCommand::Ipc(m) => out.push(ImRequest::Ipc(m.clone())),
                SessionCommand::ModeIndicator { vi_on } => out.push(ImRequest::Mode(*vi_on)),
                SessionCommand::CaretLeft { n } if *n > 0 => out.push(ImRequest::CaretLeft(*n)),
                SessionCommand::EmojiOpenBrowser => out.push(ImRequest::EmojiOpenBrowser),
                SessionCommand::MathSmartPaste => out.push(ImRequest::MathSmartPaste),
                // EatKey: không gửi gì (phím bị ăn). Ghost: input-method-v2 không có chữ mờ tại caret
                // (`Caps::inline_ghost = false`). Bảng Trợ lý / emoji inline: chưa có lookup UI trên wlroots.
                _ => {}
            }
        }
        if dirty {
            // Giao thức: lô áp ở commit; caret preedit đứng sau chữ commit — đẩy Commit cuối lô nhưng TRƯỚC
            // ForwardKey và CaretLeft để app nhận chữ đã chốt rồi mới nhận phím gốc hoặc dịch caret.
            let after_commit = out
                .iter()
                .position(|r| matches!(r, ImRequest::ForwardKey | ImRequest::CaretLeft(_)));
            match after_commit {
                Some(i) => out.insert(i, ImRequest::Commit),
                None => out.push(ImRequest::Commit),
            }
        }
        out
    }
}
