// SPDX-License-Identifier: GPL-3.0-or-later
//! E273 (#547) — Máy trạng thái `zwp_input_method_v2::done` thuần đa nền tảng (G22, S3, G8).
//!
//! Tách toàn bộ quyết định vòng đời `Session` / `Applier` / `secure` / `surrounding` khỏi
//! socket Wayland để kiểm thử hồi quy P/N/B trên cả Windows, macOS và Linux.

use crate::apply::{Applier, ImRequest};
use textvn_config::Config;
use textvn_session::compose::ComposePolicy;
use textvn_session::{Caps, Session, SessionEvent};

/// `zwp_text_input_v3.content_purpose.password` (8) — ô mật khẩu ⇒ session passthrough (S3).
pub const PURPOSE_PASSWORD: u32 = 8;
/// `zwp_text_input_v3.content_purpose.pin` (9) — ô mã PIN ⇒ session passthrough (S3).
pub const PURPOSE_PIN: u32 = 9;

/// Năng lực `input-method-v2` khai báo cho `Session`.
pub fn wayland_caps() -> Caps {
    Caps {
        preedit: true,
        surrounding_text: true,
        delete_surrounding: true,
        inline_ghost: false,
        key_up_events: true,
        forward_key: true,
    }
}

/// Kiểm tra `content_purpose` có phải ô nhạy cảm (mật khẩu / PIN) theo S3 hay không.
pub fn is_secure_purpose(purpose: u32) -> bool {
    matches!(purpose, PURPOSE_PASSWORD | PURPOSE_PIN)
}

/// Gói trạng thái double-buffer tích luỹ trước mỗi sự kiện `zwp_input_method_v2::done`.
#[derive(Default, Debug, Clone)]
pub struct Pending {
    pub active: Option<bool>,
    /// `surrounding_text(text, cursor, anchor)` — offset theo byte UTF-8.
    pub surrounding: Option<(String, u32, u32)>,
    pub purpose: Option<u32>,
}

/// Trạng thái thuần của một phiên `zwp_input_method_v2` (không giữ tài nguyên Wayland).
pub struct DoneCore {
    pub active: bool,
    pub secure: bool,
    pub session: Option<Session>,
    pub enter_mark: textvn_session::reset::ResetTracker,
    pub applier: Applier,
    pub surrounding: Option<(String, u32, u32)>,
}

impl Default for DoneCore {
    fn default() -> Self {
        Self::new()
    }
}

impl DoneCore {
    pub fn new() -> Self {
        Self {
            active: false,
            secure: false,
            session: None,
            enter_mark: textvn_session::reset::ResetTracker::new(),
            applier: Applier::new(),
            surrounding: None,
        }
    }

    /// Chạy một sự kiện `SessionEvent` qua `Session` + `Applier`, trả về danh sách yêu cầu Wayland.
    pub fn feed(&mut self, ev: SessionEvent<'_>) -> Vec<ImRequest> {
        let Some(s) = self.session.as_mut() else {
            return Vec::new();
        };
        let cmds = s.event(ev);
        self.applier.apply(cmds.as_slice())
    }

    /// Áp gói `Pending` tại mốc `done` (E273 / S3 / G8).
    ///
    /// - Lúc `activate`: gắn `set_key_context_ref(secure, ...)` ngay cho `Session` để ô mật khẩu/PIN
    ///   bật ngay chế độ passthrough từ phím đầu tiên.
    /// - Giữa phiên `active`: khi `p.purpose` làm đổi cờ `secure`, đóng/reset mọi preedit cũ, xoá sạch
    ///   `surrounding` trong RAM nếu vào ô mật khẩu, và đồng bộ `set_key_context_ref(new_secure, ...)`
    ///   + `SessionEvent::FocusIn { secure: new_secure, ... }` cho `Session`.
    /// - Mọi gói `p.surrounding` đến trong lúc `self.secure == true` đều bị từ chối và xoá bỏ (S3 / G8).
    pub fn apply_done(
        &mut self,
        p: Pending,
        config: &Config,
        now_ms: u64,
    ) -> (bool, bool, Vec<ImRequest>) {
        apply_done_fields(
            &mut self.active,
            &mut self.secure,
            &mut self.session,
            &mut self.enter_mark,
            &mut self.applier,
            &mut self.surrounding,
            p,
            config,
            now_ms,
        )
    }
}

/// Máy trạng thái `done` dùng chung trực tiếp bởi `wl::State` và `DoneCore` (G22, E273).
#[allow(clippy::too_many_arguments)]
pub fn apply_done_fields(
    state_active: &mut bool,
    state_secure: &mut bool,
    state_session: &mut Option<Session>,
    enter_mark: &mut textvn_session::reset::ResetTracker,
    applier: &mut Applier,
    surrounding: &mut Option<(String, u32, u32)>,
    p: Pending,
    config: &Config,
    now_ms: u64,
) -> (bool, bool, Vec<ImRequest>) {
    let mut reqs = Vec::new();
    let mut activated = false;
    let mut deactivated = false;

    let feed_ev = |sess: &mut Option<Session>, app: &mut Applier, ev: SessionEvent<'_>| {
        if let Some(s) = sess.as_mut() {
            let cmds = s.event(ev);
            app.apply(cmds.as_slice())
        } else {
            Vec::new()
        }
    };

    if let Some(active) = p.active {
        if active && !*state_active {
            *state_active = true;
            activated = true;
            *applier = Applier::new();
            let mut s = Session::with_config(wayland_caps(), ComposePolicy::LINUX, config.clone());
            s.set_inline_emoji_supported(false);
            s.set_idle_poll(true);
            s.set_doc_model(true);
            let secure = p.purpose.is_some_and(is_secure_purpose);
            *state_secure = secure;
            *surrounding = None;
            s.restore_enter_mark(*enter_mark);
            s.set_key_context_ref(secure, 0, 0, -1, "", None);
            let _ = s.event(SessionEvent::FocusIn {
                app_id: "",
                field_role: 0,
                secure,
                terminal: false,
                now_ms,
            });
            *state_session = Some(s);
        } else if !active && *state_active {
            reqs.extend(feed_ev(state_session, applier, SessionEvent::FocusOut));
            *state_active = false;
            deactivated = true;
            if let Some(s) = state_session.take() {
                *enter_mark = s.enter_mark();
            }
            *surrounding = None;
            *state_secure = false;
        }
    }
    if let Some(purpose) = p.purpose {
        let new_secure = is_secure_purpose(purpose);
        if !activated && !deactivated && *state_active && new_secure != *state_secure {
            *state_secure = new_secure;
            if new_secure {
                reqs.extend(feed_ev(
                    state_session,
                    applier,
                    SessionEvent::Reset {
                        kind: textvn_session::ResetKind::App,
                        now_ms,
                    },
                ));
                *applier = Applier::new();
                *surrounding = None;
            }
            if let Some(s) = state_session.as_mut() {
                s.set_key_context_ref(new_secure, 0, 0, -1, "", None);
            }
            reqs.extend(feed_ev(
                state_session,
                applier,
                SessionEvent::FocusIn {
                    app_id: "",
                    field_role: 0,
                    secure: new_secure,
                    terminal: false,
                    now_ms,
                },
            ));
        } else if !*state_active {
            *state_secure = false;
        } else {
            *state_secure = new_secure;
        }
    }
    if let Some((text, cursor, anchor)) = p.surrounding {
        if *state_active && !*state_secure {
            applier.set_surrounding(&text, cursor);
            *surrounding = Some((text, cursor, anchor));
            if let Some(before) = applier.surrounding_before().map(str::to_owned) {
                reqs.extend(feed_ev(
                    state_session,
                    applier,
                    SessionEvent::Surrounding { before: &before },
                ));
            }
        } else {
            *surrounding = None;
        }
    }
    (activated, deactivated, reqs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_ascii(core: &mut DoneCore, s: &str) -> Vec<ImRequest> {
        let mut all = Vec::new();
        for (idx, b) in s.bytes().enumerate() {
            let vk = b.to_ascii_uppercase() as u32;
            all.extend(core.feed(SessionEvent::KeyDown {
                vk,
                ch: b as u32,
                mods: 0,
                now_ms: 100 + idx as u64,
            }));
        }
        all
    }

    #[test]
    fn e273_purpose_password_after_activate_switches_session_to_secure_and_purges_surrounding() {
        let cfg = Config::default();
        let mut core = DoneCore::new();

        // Bước 1: Client gửi `activate` + `surrounding` ở ô thường (`purpose = None`).
        core.apply_done(
            Pending {
                active: Some(true),
                surrounding: Some(("xin chao".to_string(), 8, 8)),
                purpose: None,
            },
            &cfg,
            10,
        );
        assert!(core.surrounding.is_some());

        // Bước 2 (P): Ở khung `done` kế tiếp, client báo `PURPOSE_PASSWORD` (và thậm chí gửi kèm surrounding).
        core.apply_done(
            Pending {
                active: None,
                surrounding: Some(("bi_mat".to_string(), 6, 6)),
                purpose: Some(PURPOSE_PASSWORD),
            },
            &cfg,
            20,
        );
        assert!(core.secure, "cờ secure phải bật");
        assert!(
            core.surrounding.is_none(),
            "E273 (S3/G8): ô mật khẩu tuyệt đối không được lưu surrounding_text trong RAM"
        );

        // Gõ `tieengs` trong ô mật khẩu: Session phải passthrough hoàn toàn (ForwardKey, KHÔNG Preedit/Commit `tiếng`).
        let reqs = type_ascii(&mut core, "tieengs");
        let leaked_vi = reqs.iter().any(|r| match r {
            ImRequest::SetPreedit { text, .. } => text.contains('ê') || text.contains('ế'),
            ImRequest::CommitString(text) => text.contains('ê') || text.contains('ế'),
            _ => false,
        });
        assert!(
            !leaked_vi,
            "E273: ô mật khẩu nhận content_type sau activate vẫn biến đổi dấu tiếng Việt: {reqs:?}"
        );
    }

    #[test]
    fn e273_purpose_password_back_to_normal_restores_vietnamese_and_same_purpose_keeps_preedit() {
        let cfg = Config::default();
        let mut core = DoneCore::new();

        // Mở thẳng ở ô mật khẩu (PURPOSE_PIN) -> phím đầu tiên PHẢI passthrough (không có `tiê`),
        // sau đó chuyển sang ô thường (purpose = 0) trong cùng phiên active (B).
        core.apply_done(
            Pending {
                active: Some(true),
                surrounding: None,
                purpose: Some(PURPOSE_PIN),
            },
            &cfg,
            10,
        );
        let pin_reqs = type_ascii(&mut core, "tiee");
        assert!(
            !pin_reqs
                .iter()
                .any(|r| matches!(r, ImRequest::SetPreedit { text, .. } if text.contains('ê'))),
            "E273: mở thẳng ở PURPOSE_PIN không được gõ tiếng Việt, thực tế: {pin_reqs:?}"
        );

        core.apply_done(
            Pending {
                active: None,
                surrounding: None,
                purpose: Some(0),
            },
            &cfg,
            20,
        );
        assert!(!core.secure);

        // Gõ `tiee` -> phải đang có preedit `tiê`.
        let reqs1 = type_ascii(&mut core, "tiee");
        assert!(
            reqs1
                .iter()
                .any(|r| matches!(r, ImRequest::SetPreedit { text, .. } if text == "tiê")),
            "E273: chuyển từ ô PIN về ô thường phải gõ lại được tiếng Việt, thực tế: {reqs1:?}"
        );

        // (N): `done` lặp lại cùng `purpose = Some(0)` không đổi `secure` -> KHÔNG được làm đứt chữ đang soạn `tiê`.
        core.apply_done(
            Pending {
                active: None,
                surrounding: None,
                purpose: Some(0),
            },
            &cfg,
            30,
        );
        let reqs2 = type_ascii(&mut core, "ngs");
        assert!(
            reqs2
                .iter()
                .any(|r| matches!(r, ImRequest::SetPreedit { text, .. } if text == "tiếng")),
            "E273: purpose không đổi không được reset preedit đang gõ dở, thực tế: {reqs2:?}"
        );
    }
}
