// SPDX-License-Identifier: GPL-3.0-or-later
//! WL-1 — vòng lặp Wayland: `zwp_input_method_v2` (+ keyboard grab) và `zwp_virtual_keyboard_v1` (trả phím
//! không bị ăn cho app). Mọi quyết định gõ đến từ `textvn_session::Session` (G22); ở đây chỉ:
//! keycode → keysym (libxkbcommon) → `(vk, ch, mods)` (`textvn_session::xkb`) → `Session::event` →
//! `apply::Applier` → request giao thức. G8: không bao giờ log phím/chữ (chỉ trạng thái/lỗi).

use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::time::{Duration, Instant};

use textvn_session::compose::ComposePolicy;
use textvn_session::xkb::{self as keys, ModState};
use textvn_session::{Caps, Session, SessionEvent, TimerId};
use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::{wl_keyboard, wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, WEnum};
use wayland_protocols_misc::zwp_input_method_v2::client::{
    zwp_input_method_keyboard_grab_v2::{self, ZwpInputMethodKeyboardGrabV2},
    zwp_input_method_manager_v2::ZwpInputMethodManagerV2,
    zwp_input_method_v2::{self, ZwpInputMethodV2},
};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1,
    zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1,
};
use xkbcommon::xkb;

use crate::apply::{Applier, ImRequest};

/// `zwp_text_input_v3.content_purpose.password` (8) — ô mật khẩu ⇒ session passthrough (S3).
const PURPOSE_PASSWORD: u32 = 8;
/// `zwp_text_input_v3.content_purpose.pin` (9).
const PURPOSE_PIN: u32 = 9;
/// `wl_keyboard.keymap_format.xkb_v1`.
const KEYMAP_FORMAT_XKB_V1: u32 = 1;

/// Năng lực input-method-v2 khai báo cho session.
fn caps() -> Caps {
    Caps {
        preedit: true,
        surrounding_text: true,
        delete_surrounding: true,
        inline_ghost: false,
        key_up_events: true,
        forward_key: true,
    }
}

/// Trạng thái double-buffer của `zwp_input_method_v2` (áp ở `done`).
#[derive(Default)]
struct Pending {
    active: Option<bool>,
    surrounding: Option<(String, u32)>,
    purpose: Option<u32>,
}

struct Keymap {
    state: xkb::State,
}

struct State {
    im: ZwpInputMethodV2,
    vk: ZwpVirtualKeyboardV1,
    grab: Option<ZwpInputMethodKeyboardGrabV2>,
    serial: u32,
    pending: Pending,
    active: bool,
    session: Option<Session>,
    applier: Applier,
    keymap: Option<Keymap>,
    vk_has_keymap: bool,
    xkb_ctx: xkb::Context,
    start: Instant,
    timers: Vec<(TimerId, Instant)>,
    /// Keycode đã trả cho app lúc nhấn ⇒ trả cả lúc nhả (và ngược lại: phím bị ăn thì nhả cũng ăn).
    forwarded: Vec<u32>,
    /// E124: config đầy đủ (engine + Trợ lý) — trước đây chỉ giữ `EngineOptions` ⇒ Trợ lý không bao giờ chạy.
    config: textvn_config::Config,
    unavailable: bool,
}

fn load_config() -> textvn_config::Config {
    textvn_config::config_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| textvn_config::parse_config(&s).ok())
        .unwrap_or_default()
}

impl State {
    fn now_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }

    fn send(&mut self, reqs: Vec<ImRequest>, key: Option<(u32, u32, u32)>) {
        for r in reqs {
            match r {
                ImRequest::DeleteSurrounding { before, after } => {
                    self.im.delete_surrounding_text(before, after)
                }
                ImRequest::CommitString(t) => self.im.commit_string(t),
                ImRequest::SetPreedit {
                    text,
                    cursor_begin,
                    cursor_end,
                } => self.im.set_preedit_string(text, cursor_begin, cursor_end),
                ImRequest::Commit => self.im.commit(self.serial),
                ImRequest::ForwardKey => {
                    if let Some((time, code, state)) = key {
                        if self.vk_has_keymap {
                            self.vk.key(time, code, state);
                            if state == 1 {
                                self.forwarded.push(code);
                            }
                        }
                    }
                }
                ImRequest::TimerStart { id, ms } => {
                    self.timers.retain(|(t, _)| *t != id);
                    self.timers
                        .push((id, Instant::now() + Duration::from_millis(u64::from(ms))));
                }
                ImRequest::TimerCancel { id } => self.timers.retain(|(t, _)| *t != id),
            }
        }
    }

    fn feed(&mut self, ev: SessionEvent<'_>, key: Option<(u32, u32, u32)>) {
        let Some(s) = self.session.as_mut() else {
            return;
        };
        let cmds = s.event(ev);
        let reqs = self.applier.apply(cmds.as_slice());
        self.send(reqs, key);
    }

    fn on_done(&mut self, qh: &QueueHandle<Self>) {
        self.serial = self.serial.wrapping_add(1);
        let p = std::mem::take(&mut self.pending);
        if let Some(active) = p.active {
            if active && !self.active {
                self.active = true;
                self.applier = Applier::new();
                // E124: engine + Trợ lý từ MỘT config (`Session::with_config`) — bật Mode 2 / Ctrl+Space trên Wayland.
                let mut s = Session::with_config(caps(), ComposePolicy::LINUX, self.config.clone());
                // LOOP-1: kiểm câu lúc dừng gõ chạy ở đường chậm (`run_idle`), không trong đường phím.
                s.set_idle_poll(true);
                // SF-22: `surrounding_text` của input-method-v2 đến bất đồng bộ (sau `done`) ⇒ session giữ mô hình chữ
                // trước caret (D12 của Trợ lý Mode 2 / hoàn tác / Ctrl+Space) — trước đây Wayland không báo gì.
                s.set_doc_model(true);
                let secure = matches!(p.purpose, Some(PURPOSE_PASSWORD | PURPOSE_PIN));
                let _ = s.event(SessionEvent::FocusIn {
                    app_id: "",
                    field_role: 0,
                    secure,
                    terminal: false,
                });
                self.session = Some(s);
                if self.grab.is_none() {
                    self.grab = Some(self.im.grab_keyboard(qh, ()));
                }
            } else if !active && self.active {
                self.feed(SessionEvent::FocusOut, None);
                self.active = false;
                self.session = None;
                self.timers.clear();
                if let Some(g) = self.grab.take() {
                    g.release();
                }
            }
        }
        if let Some((text, cursor)) = p.surrounding {
            self.applier.set_surrounding(&text, cursor);
            // SF-22: nền mô hình chữ trước caret của session (cùng chuỗi đã cắt tại caret).
            if let Some(before) = self.applier.surrounding_before().map(str::to_owned) {
                self.feed(SessionEvent::Surrounding { before: &before }, None);
            }
        }
    }

    fn on_key(&mut self, time: u32, code: u32, pressed: bool) {
        let Some(km) = self.keymap.as_ref() else {
            return;
        };
        let keysym = km.state.key_get_one_sym(xkb::Keycode::new(code + 8)).raw();
        let mods = mod_state(&km.state).mods();
        let (vk, ch) = keys::key(keysym);
        let key = Some((time, code, u32::from(pressed)));
        if pressed {
            let now = self.now_ms();
            self.feed(
                SessionEvent::KeyDown {
                    vk,
                    ch,
                    mods,
                    now_ms: now,
                },
                key,
            );
        } else {
            let now = self.now_ms();
            let was_forwarded = self.forwarded.contains(&code);
            self.forwarded.retain(|c| *c != code);
            self.feed(
                SessionEvent::KeyUp {
                    vk,
                    mods,
                    now_ms: now,
                },
                None,
            );
            if was_forwarded && self.vk_has_keymap {
                self.vk.key(time, code, 0);
            }
        }
    }

    /// LOOP-1: đường chậm — chạy việc session đang chờ khi vòng lặp rảnh (sau khi đã xử lý hết sự kiện).
    fn run_idle(&mut self) {
        let now_ms = self.now_ms();
        let Some(s) = self.session.as_mut() else {
            return;
        };
        if !s.idle_pending() {
            return;
        }
        let cmds = s.poll_idle(textvn_session::ASSIST_CHECK_COST_US, now_ms);
        let reqs = self.applier.apply(cmds.as_slice());
        self.send(reqs, None);
    }

    fn fire_timers(&mut self) {
        let now = Instant::now();
        let due: Vec<TimerId> = self
            .timers
            .iter()
            .filter(|(_, at)| *at <= now)
            .map(|(id, _)| *id)
            .collect();
        self.timers.retain(|(_, at)| *at > now);
        for id in due {
            let now_ms = self.now_ms();
            self.feed(SessionEvent::Timer { id, now_ms }, None);
        }
    }

    fn next_timeout_ms(&self) -> i32 {
        let now = Instant::now();
        self.timers
            .iter()
            .map(|(_, at)| at.saturating_duration_since(now).as_millis().min(60_000) as i32)
            .min()
            .unwrap_or(-1)
    }
}

fn mod_state(st: &xkb::State) -> ModState {
    let on = |name: &str| st.mod_name_is_active(name, xkb::STATE_MODS_EFFECTIVE);
    ModState {
        shift: on(xkb::MOD_NAME_SHIFT),
        ctrl: on(xkb::MOD_NAME_CTRL),
        alt: on(xkb::MOD_NAME_ALT),
        super_: on(xkb::MOD_NAME_LOGO),
        meta: false,
        caps: on(xkb::MOD_NAME_CAPS),
    }
}

/// Chạy bộ gõ tới khi compositor báo `unavailable` (đã có bộ gõ khác) hoặc mất kết nối.
pub fn run() -> Result<(), String> {
    let conn =
        Connection::connect_to_env().map_err(|e| format!("không kết nối được Wayland: {e}"))?;
    let (globals, mut queue): (_, EventQueue<State>) =
        registry_queue_init(&conn).map_err(|e| format!("registry: {e}"))?;
    let qh = queue.handle();
    let seat: wl_seat::WlSeat = globals
        .bind(&qh, 1..=7, ())
        .map_err(|e| format!("thiếu wl_seat: {e}"))?;
    let imm: ZwpInputMethodManagerV2 = globals.bind(&qh, 1..=1, ()).map_err(|e| {
        format!("compositor không có zwp_input_method_manager_v2 (cần wlroots): {e}")
    })?;
    let vkm: ZwpVirtualKeyboardManagerV1 = globals
        .bind(&qh, 1..=1, ())
        .map_err(|e| format!("compositor không có zwp_virtual_keyboard_manager_v1: {e}"))?;
    let im = imm.get_input_method(&seat, &qh, ());
    let vk = vkm.create_virtual_keyboard(&seat, &qh, ());
    let mut state = State {
        im,
        vk,
        grab: None,
        serial: 0,
        pending: Pending::default(),
        active: false,
        session: None,
        applier: Applier::new(),
        keymap: None,
        vk_has_keymap: false,
        xkb_ctx: xkb::Context::new(xkb::CONTEXT_NO_FLAGS),
        start: Instant::now(),
        timers: Vec::new(),
        forwarded: Vec::new(),
        config: load_config(),
        unavailable: false,
    };
    eprintln!("textvn-wayland-im: sẵn sàng (input-method-v2)");
    while !state.unavailable {
        queue.flush().map_err(|e| format!("flush: {e}"))?;
        queue
            .dispatch_pending(&mut state)
            .map_err(|e| format!("dispatch: {e}"))?;
        if let Some(guard) = queue.prepare_read() {
            let fd = guard.connection_fd().as_raw_fd();
            let mut pfd = libc::pollfd {
                fd,
                events: libc::POLLIN,
                revents: 0,
            };
            // SAFETY: một pollfd hợp lệ trên stack, fd sống trong suốt lời gọi (guard giữ kết nối).
            let n = unsafe { libc::poll(&mut pfd, 1, state.next_timeout_ms()) };
            if n > 0 {
                guard.read().map_err(|e| format!("đọc Wayland: {e}"))?;
            } else {
                drop(guard);
            }
        }
        queue
            .dispatch_pending(&mut state)
            .map_err(|e| format!("dispatch: {e}"))?;
        state.fire_timers();
        state.run_idle();
    }
    Err("compositor báo bộ gõ không khả dụng (đã có input method khác)".into())
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for State {
    fn event(
        _: &mut Self,
        _: &wl_seat::WlSeat,
        _: wl_seat::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwpInputMethodManagerV2, ()> for State {
    fn event(
        _: &mut Self,
        _: &ZwpInputMethodManagerV2,
        _: <ZwpInputMethodManagerV2 as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwpVirtualKeyboardManagerV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &ZwpVirtualKeyboardManagerV1,
        _: <ZwpVirtualKeyboardManagerV1 as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwpVirtualKeyboardV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &ZwpVirtualKeyboardV1,
        _: <ZwpVirtualKeyboardV1 as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwpInputMethodV2, ()> for State {
    fn event(
        st: &mut Self,
        _: &ZwpInputMethodV2,
        event: zwp_input_method_v2::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        use zwp_input_method_v2::Event;
        match event {
            Event::Activate => st.pending.active = Some(true),
            Event::Deactivate => st.pending.active = Some(false),
            Event::SurroundingText { text, cursor, .. } => {
                st.pending.surrounding = Some((text, cursor))
            }
            Event::ContentType { purpose, .. } => st.pending.purpose = Some(enum_u32(purpose)),
            Event::Done => st.on_done(qh),
            Event::Unavailable => st.unavailable = true,
            _ => {}
        }
    }
}

/// Enum chéo giao thức (`zwp_text_input_v3.content_purpose`) có thể sinh ra `WEnum<_>` hoặc `u32`.
fn enum_u32<T: Into<u32>>(v: WEnum<T>) -> u32 {
    match v {
        WEnum::Value(x) => x.into(),
        WEnum::Unknown(x) => x,
    }
}

impl Dispatch<ZwpInputMethodKeyboardGrabV2, ()> for State {
    fn event(
        st: &mut Self,
        _: &ZwpInputMethodKeyboardGrabV2,
        event: zwp_input_method_keyboard_grab_v2::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use zwp_input_method_keyboard_grab_v2::Event;
        match event {
            Event::Keymap { format, fd, size } => st.on_keymap(format, fd, size),
            Event::Key {
                time, key, state, ..
            } => {
                let pressed = matches!(state, WEnum::Value(wl_keyboard::KeyState::Pressed));
                st.on_key(time, key, pressed);
            }
            Event::Modifiers {
                mods_depressed,
                mods_latched,
                mods_locked,
                group,
                ..
            } => {
                if let Some(km) = st.keymap.as_mut() {
                    km.state
                        .update_mask(mods_depressed, mods_latched, mods_locked, 0, 0, group);
                }
                if st.vk_has_keymap {
                    st.vk
                        .modifiers(mods_depressed, mods_latched, mods_locked, group);
                }
            }
            _ => {}
        }
    }
}

impl State {
    fn on_keymap(&mut self, format: WEnum<wl_keyboard::KeymapFormat>, fd: OwnedFd, size: u32) {
        if !matches!(format, WEnum::Value(wl_keyboard::KeymapFormat::XkbV1)) {
            return;
        }
        // Bàn phím ảo dùng CÙNG keymap của bàn phím thật ⇒ phím trả lại cho app giữ nguyên layout.
        self.vk.keymap(KEYMAP_FORMAT_XKB_V1, fd.as_fd(), size);
        self.vk_has_keymap = true;
        // SAFETY: fd/size do compositor gửi theo giao thức wl_keyboard.keymap (xkb_v1, mmap được).
        let km = unsafe {
            xkb::Keymap::new_from_fd(
                &self.xkb_ctx,
                fd,
                size as usize,
                xkb::KEYMAP_FORMAT_TEXT_V1,
                xkb::KEYMAP_COMPILE_NO_FLAGS,
            )
        };
        match km {
            Ok(Some(km)) => {
                self.keymap = Some(Keymap {
                    state: xkb::State::new(&km),
                })
            }
            _ => eprintln!(
                "textvn-wayland-im: keymap không đọc được — bỏ qua phím tới khi có keymap mới"
            ),
        }
    }
}
