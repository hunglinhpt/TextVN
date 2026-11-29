// SPDX-License-Identifier: GPL-3.0-or-later
//! WL-1c — app thử cho e2e Wayland trên CI (`tools/e2e/wayland-im-e2e.sh`): một cửa sổ xdg tối giản nhận focus,
//! bật `zwp_text_input_v3` và áp đúng luật `done` của giao thức (xoá → commit → preedit), cộng phím mà bộ gõ trả
//! lại qua `wl_keyboard` (Space, Backspace…). Hết `--seconds` thì in văn bản cuối (một dòng) ra stdout.
//! Chỉ dùng cho kiểm thử — văn bản là chuỗi phím giả lập của CI, không phải người dùng (G8).

#[cfg(not(all(target_os = "linux", feature = "wayland")))]
fn main() {
    eprintln!("wl-textprobe: chỉ chạy trên Linux và cần build với `--features wayland` (E117).");
}

#[cfg(all(target_os = "linux", feature = "wayland"))]
fn main() -> std::process::ExitCode {
    match probe::run() {
        Ok(text) => {
            println!("{text}");
            std::process::ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("wl-textprobe: {e}");
            std::process::ExitCode::from(1)
        }
    }
}

#[cfg(all(target_os = "linux", feature = "wayland"))]
mod probe {
    use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
    use std::time::{Duration, Instant};

    use wayland_client::globals::{registry_queue_init, GlobalListContents};
    use wayland_client::protocol::{
        wl_buffer, wl_compositor, wl_keyboard, wl_registry, wl_seat, wl_shm, wl_shm_pool,
        wl_surface,
    };
    use wayland_client::{Connection, Dispatch, QueueHandle, WEnum};
    use wayland_protocols::wp::text_input::zv3::client::{
        zwp_text_input_manager_v3::ZwpTextInputManagerV3,
        zwp_text_input_v3::{self, ZwpTextInputV3},
    };
    use wayland_protocols::xdg::shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base};
    use xkbcommon::xkb;

    const W: i32 = 64;
    const H: i32 = 64;

    #[derive(Default)]
    struct Pending {
        preedit: Option<String>,
        commit: Option<String>,
        delete_before: u32,
    }

    struct St {
        text: String,
        preedit: String,
        pending: Pending,
        ti: ZwpTextInputV3,
        surface: wl_surface::WlSurface,
        buffer: Option<wl_buffer::WlBuffer>,
        shm: wl_shm::WlShm,
        configured: bool,
        xkb_ctx: xkb::Context,
        xkb_state: Option<xkb::State>,
        enabled: bool,
        /// Chẩn đoán (chỉ đếm — G8): keymap, keyboard enter, phím nhận, `done` của text-input.
        n_keymap: u32,
        n_enter: u32,
        n_keys: u32,
        n_done: u32,
    }

    fn arg_seconds() -> u64 {
        let a: Vec<String> = std::env::args().collect();
        a.iter()
            .position(|x| x == "--seconds")
            .and_then(|i| a.get(i + 1))
            .and_then(|v| v.parse().ok())
            .unwrap_or(10)
    }

    pub fn run() -> Result<String, String> {
        let deadline = Instant::now() + Duration::from_secs(arg_seconds());
        let conn = Connection::connect_to_env().map_err(|e| format!("kết nối: {e}"))?;
        let (globals, mut queue) =
            registry_queue_init::<St>(&conn).map_err(|e| format!("registry: {e}"))?;
        let qh = queue.handle();
        let compositor: wl_compositor::WlCompositor = globals
            .bind(&qh, 4..=6, ())
            .map_err(|e| format!("wl_compositor: {e}"))?;
        let shm: wl_shm::WlShm = globals
            .bind(&qh, 1..=1, ())
            .map_err(|e| format!("wl_shm: {e}"))?;
        let wm: xdg_wm_base::XdgWmBase = globals
            .bind(&qh, 1..=5, ())
            .map_err(|e| format!("xdg_wm_base: {e}"))?;
        let seat: wl_seat::WlSeat = globals
            .bind(&qh, 1..=7, ())
            .map_err(|e| format!("wl_seat: {e}"))?;
        let tim: ZwpTextInputManagerV3 = globals
            .bind(&qh, 1..=1, ())
            .map_err(|e| format!("zwp_text_input_manager_v3: {e}"))?;
        let surface = compositor.create_surface(&qh, ());
        let xs = wm.get_xdg_surface(&surface, &qh, ());
        let top = xs.get_toplevel(&qh, ());
        top.set_title("textvn-wl-textprobe".into());
        surface.commit();
        let _kb = seat.get_keyboard(&qh, ());
        let ti = tim.get_text_input(&seat, &qh, ());
        let mut st = St {
            text: String::new(),
            preedit: String::new(),
            pending: Pending::default(),
            ti,
            surface,
            buffer: None,
            shm,
            configured: false,
            xkb_ctx: xkb::Context::new(xkb::CONTEXT_NO_FLAGS),
            xkb_state: None,
            enabled: false,
            n_keymap: 0,
            n_enter: 0,
            n_keys: 0,
            n_done: 0,
        };
        eprintln!("wl-textprobe: sẵn sàng");
        while Instant::now() < deadline {
            queue.flush().map_err(|e| format!("flush: {e}"))?;
            queue
                .dispatch_pending(&mut st)
                .map_err(|e| format!("dispatch: {e}"))?;
            if let Some(guard) = queue.prepare_read() {
                let mut pfd = libc::pollfd {
                    fd: guard.connection_fd().as_raw_fd(),
                    events: libc::POLLIN,
                    revents: 0,
                };
                // SAFETY: một pollfd hợp lệ trên stack; guard giữ kết nối sống trong lời gọi.
                let n = unsafe { libc::poll(&mut pfd, 1, 100) };
                if n > 0 {
                    guard.read().map_err(|e| format!("đọc: {e}"))?;
                }
            }
            queue
                .dispatch_pending(&mut st)
                .map_err(|e| format!("dispatch: {e}"))?;
        }
        eprintln!(
            "wl-textprobe: text-input {} · keymap {} · keyboard-enter {} · phím {} · done {}",
            if st.enabled {
                "đã bật"
            } else {
                "CHƯA bật"
            },
            st.n_keymap,
            st.n_enter,
            st.n_keys,
            st.n_done
        );
        Ok(st.text)
    }

    impl St {
        fn draw(&mut self, qh: &QueueHandle<Self>) {
            let size = (W * H * 4) as usize;
            // SAFETY: memfd mới, đọc/ghi bởi compositor qua wl_shm; đóng khi OwnedFd rơi khỏi phạm vi.
            let fd = unsafe {
                let raw = libc::memfd_create(c"textvn-probe".as_ptr(), 0);
                if raw < 0 {
                    return;
                }
                libc::ftruncate(raw, size as libc::off_t);
                OwnedFd::from_raw_fd(raw)
            };
            let pool = self.shm.create_pool(fd.as_fd(), size as i32, qh, ());
            let buf = pool.create_buffer(0, W, H, W * 4, wl_shm::Format::Argb8888, qh, ());
            pool.destroy();
            self.surface.attach(Some(&buf), 0, 0);
            self.surface.commit();
            self.buffer = Some(buf);
        }

        fn enable_text_input(&mut self) {
            self.ti.enable();
            self.ti.set_surrounding_text(
                self.text.clone(),
                self.text.len() as i32,
                self.text.len() as i32,
            );
            self.ti.commit();
            self.enabled = true;
        }

        fn apply_done(&mut self) {
            let p = std::mem::take(&mut self.pending);
            let mut keep = self.text.len().saturating_sub(p.delete_before as usize);
            while keep > 0 && !self.text.is_char_boundary(keep) {
                keep -= 1;
            }
            self.text.truncate(keep);
            if let Some(c) = p.commit {
                self.text.push_str(&c);
            }
            self.preedit = p.preedit.unwrap_or_default();
            if self.enabled {
                self.ti.set_surrounding_text(
                    self.text.clone(),
                    self.text.len() as i32,
                    self.text.len() as i32,
                );
                self.ti.commit();
            }
        }

        fn on_key(&mut self, code: u32) {
            let Some(s) = self.xkb_state.as_ref() else {
                return;
            };
            let kc = xkb::Keycode::new(code + 8);
            match s.key_get_one_sym(kc).raw() {
                0xff08 => {
                    self.text.pop();
                }
                0xff0d => self.text.push('\n'),
                _ => {
                    let u = s.key_get_utf8(kc);
                    if !u.is_empty() && !u.chars().any(char::is_control) {
                        self.text.push_str(&u);
                    }
                }
            }
        }
    }

    macro_rules! ignore {
        ($t:ty) => {
            impl Dispatch<$t, ()> for St {
                fn event(
                    _: &mut Self,
                    _: &$t,
                    _: <$t as wayland_client::Proxy>::Event,
                    _: &(),
                    _: &Connection,
                    _: &QueueHandle<Self>,
                ) {
                }
            }
        };
    }
    ignore!(wl_compositor::WlCompositor);
    ignore!(wl_shm::WlShm);
    ignore!(wl_shm_pool::WlShmPool);
    ignore!(wl_buffer::WlBuffer);
    ignore!(wl_surface::WlSurface);
    ignore!(wl_seat::WlSeat);
    ignore!(xdg_toplevel::XdgToplevel);
    ignore!(ZwpTextInputManagerV3);

    impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for St {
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

    impl Dispatch<xdg_wm_base::XdgWmBase, ()> for St {
        fn event(
            _: &mut Self,
            wm: &xdg_wm_base::XdgWmBase,
            event: xdg_wm_base::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            if let xdg_wm_base::Event::Ping { serial } = event {
                wm.pong(serial);
            }
        }
    }

    impl Dispatch<xdg_surface::XdgSurface, ()> for St {
        fn event(
            st: &mut Self,
            xs: &xdg_surface::XdgSurface,
            event: xdg_surface::Event,
            _: &(),
            _: &Connection,
            qh: &QueueHandle<Self>,
        ) {
            if let xdg_surface::Event::Configure { serial } = event {
                xs.ack_configure(serial);
                if !st.configured {
                    st.configured = true;
                    st.draw(qh);
                } else {
                    st.surface.commit();
                }
            }
        }
    }

    impl Dispatch<wl_keyboard::WlKeyboard, ()> for St {
        fn event(
            st: &mut Self,
            _: &wl_keyboard::WlKeyboard,
            event: wl_keyboard::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            match event {
                wl_keyboard::Event::Keymap { format, fd, size } => {
                    st.n_keymap += 1;
                    if matches!(format, WEnum::Value(wl_keyboard::KeymapFormat::XkbV1)) {
                        // SAFETY: fd/size theo giao thức wl_keyboard.keymap (xkb_v1).
                        let km = unsafe {
                            xkb::Keymap::new_from_fd(
                                &st.xkb_ctx,
                                fd,
                                size as usize,
                                xkb::KEYMAP_FORMAT_TEXT_V1,
                                xkb::KEYMAP_COMPILE_NO_FLAGS,
                            )
                        };
                        if let Ok(Some(km)) = km {
                            st.xkb_state = Some(xkb::State::new(&km));
                        }
                    }
                }
                wl_keyboard::Event::Modifiers {
                    mods_depressed,
                    mods_latched,
                    mods_locked,
                    group,
                    ..
                } => {
                    if let Some(s) = st.xkb_state.as_mut() {
                        s.update_mask(mods_depressed, mods_latched, mods_locked, 0, 0, group);
                    }
                }
                wl_keyboard::Event::Enter { .. } => st.n_enter += 1,
                wl_keyboard::Event::Key { key, state, .. } => {
                    st.n_keys += 1;
                    if matches!(state, WEnum::Value(wl_keyboard::KeyState::Pressed)) {
                        st.on_key(key);
                    }
                }
                _ => {}
            }
        }
    }

    impl Dispatch<ZwpTextInputV3, ()> for St {
        fn event(
            st: &mut Self,
            _: &ZwpTextInputV3,
            event: zwp_text_input_v3::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            use zwp_text_input_v3::Event;
            match event {
                Event::Enter { .. } => st.enable_text_input(),
                Event::Leave { .. } => {
                    st.ti.disable();
                    st.ti.commit();
                    st.enabled = false;
                }
                Event::PreeditString { text, .. } => st.pending.preedit = text,
                Event::CommitString { text } => st.pending.commit = text,
                Event::DeleteSurroundingText { before_length, .. } => {
                    st.pending.delete_before = before_length
                }
                Event::Done { .. } => {
                    st.n_done += 1;
                    st.apply_done();
                }
                _ => {}
            }
        }
    }
}
