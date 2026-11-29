// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-SO pha 2c (TSF): session CÓ engine (`textvn_session::Session::with_engine`, chính sách TSF)
//! chạy song song mã cũ khi `TEXTVN_SESSION_SHADOW=1` (CI/dev), giống `lc_engine_shadow` của
//! IBus/Fcitx5.
//!
//! Session nhận đúng những phím TIP sẽ đưa cho nó khi thay mã cũ: mọi key-down qua `handle_key` và
//! key-up qua `handle_key_up`, trừ phím đã bị nhánh RIÊNG của adapter tiêu thụ (overlay trợ lý, bảng
//! Emoji, chuyển mã, phím tắt Math, ô do hook sở hữu…). Mỗi phím so:
//! - quyết định ăn/forward (key-down);
//! - tổng ký tự đã xoá và chữ đã chốt (composition kết thúc với chữ đó) trong phím — móc ở
//!   `apply_plan`, `finish`, `end_composition`;
//! - chữ đang soạn sau phím (`comp_text`);
//! - chế độ Việt/Anh sau phím.
//!
//! Mã cũ vẫn là thứ DUY NHẤT được áp. Nhánh riêng adapter đổi engine/document ⇒ resync (chốt +
//! reset). Lệch ⇒ ghi TÊN trường + số đếm vào `TEXTVN_SESSION_SHADOW_LOG` (G8: không bao giờ chữ),
//! rồi resync để một lệch không kéo theo cả chuỗi.

use std::io::Write as _;

use textvn_session::compose::ComposePolicy;
use textvn_session::{Caps, ResetKind, Session, SessionCommand, SessionEvent};

/// Đường đi của phím hiện tại (chỉ được nâng mức trong một phím: `Feed` < `FeedResync` < `Skip`
/// < `Resync`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Route {
    /// Phím tới session ⇒ đưa vào + so.
    Feed,
    /// Đã tới session nhưng mã cũ rẽ nhánh session chưa có ⇒ đưa vào, resync, không so.
    FeedResync,
    /// Nhánh riêng adapter tiêu thụ, engine/document không đổi ⇒ bỏ qua.
    Skip,
    /// Nhánh riêng adapter tiêu thụ và đổi engine/document ⇒ resync.
    Resync,
}

/// Kết quả mã cũ của một phím.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Legacy<'a> {
    /// Mã cũ nuốt phím (chỉ so ở key-down).
    pub eaten: bool,
    /// Chữ đang soạn sau phím.
    pub comp_after: &'a [char],
    /// Tiếng Việt bật sau phím.
    pub vi_on_after: bool,
}

/// Bóng session có engine của một thread TSF.
pub struct EngineShadow {
    session: Session,
    origin: std::time::Instant,
    now_override_ms: Option<u64>,
    log_path: Option<std::path::PathBuf>,
    /// Số phím đã so / lệch / resync.
    pub keys: u32,
    pub mismatches: u32,
    pub resyncs: u32,
    vi_on: Option<bool>,
    field: Option<(bool, bool)>,
    preedit: String,
    route: Route,
    legacy_del: u32,
    legacy_commit: String,
    /// Key-up đã đưa (TSF có thể gọi `handle_key_up` ở CẢ pha test lẫn pha thật).
    last_up: Option<u32>,
    /// Đang giữa `begin` và key_down/key_up (document đổi lúc này thuộc về phím).
    in_key: bool,
}

impl std::fmt::Debug for EngineShadow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // G8: không in chữ.
        f.debug_struct("EngineShadow")
            .field("keys", &self.keys)
            .field("mismatches", &self.mismatches)
            .field("resyncs", &self.resyncs)
            .finish_non_exhaustive()
    }
}

impl EngineShadow {
    /// Bật nếu env `TEXTVN_SESSION_SHADOW=1`; `config_json` = config engine cũ đang dùng (`None` =
    /// mặc định).
    #[must_use]
    pub fn from_env(config_json: Option<&str>) -> Option<Self> {
        if std::env::var_os("TEXTVN_SESSION_SHADOW").is_none_or(|v| v != "1") {
            return None;
        }
        let log = std::env::var_os("TEXTVN_SESSION_SHADOW_LOG")
            .filter(|p| !p.is_empty())
            .map(std::path::PathBuf::from);
        let s = Self::new(config_json, log);
        s.log("SF-SO shadow on (session engine, TSF)");
        Some(s)
    }

    /// Bật bất kể env (test).
    #[must_use]
    pub fn new(config_json: Option<&str>, log_path: Option<std::path::PathBuf>) -> Self {
        let opts = textvn_session::engine_opts::options_from_config(
            config_json
                .and_then(|j| textvn_config::parse_config(j).ok())
                .unwrap_or_default(),
        );
        Self {
            session: Session::with_engine(Caps::none(), ComposePolicy::TSF, opts),
            origin: std::time::Instant::now(),
            now_override_ms: None,
            log_path,
            keys: 0,
            mismatches: 0,
            resyncs: 0,
            vi_on: None,
            field: None,
            preedit: String::new(),
            route: Route::Feed,
            legacy_del: 0,
            legacy_commit: String::new(),
            last_up: None,
            in_key: false,
        }
    }

    /// Test: thay đồng hồ đơn điệu.
    pub fn set_now_ms(&mut self, now: u64) {
        self.now_override_ms = Some(now);
    }

    fn now_ms(&self) -> u64 {
        self.now_override_ms
            .unwrap_or_else(|| u64::try_from(self.origin.elapsed().as_millis()).unwrap_or(u64::MAX))
    }

    fn log(&self, line: &str) {
        let Some(path) = self.log_path.as_ref() else {
            crate::trace::event(0, format_args!("{line}"));
            return;
        };
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            let _ = writeln!(f, "textvn: {line}");
        }
    }

    /// Config engine cũ vừa nạp lại.
    pub fn reload_config(&mut self, config_json: &str) {
        if let (Ok(cfg), Some(h)) = (
            textvn_config::parse_config(config_json),
            self.session.host_mut(),
        ) {
            h.set_options(textvn_session::engine_opts::options_from_config(cfg));
        }
    }

    /// Đầu phím: đồng bộ chế độ Việt/Anh (setter thô — TSF cũ chốt từ ở cổng của chính phím này)
    /// và ô terminal; xoá nhật ký mã cũ.
    pub fn begin(&mut self, vi_on: bool, terminal: bool) {
        self.in_key = true;
        self.route = Route::Feed;
        self.legacy_del = 0;
        self.legacy_commit.clear();
        if self.vi_on != Some(vi_on) {
            self.session.set_vi_on(vi_on);
            self.vi_on = Some(vi_on);
        }
        self.set_field(false, terminal);
    }

    /// Ô secure/terminal mã cũ vừa đo (gate S3 đọc lại ở mỗi phím).
    pub fn set_field(&mut self, secure: bool, terminal: bool) {
        if self.field == Some((secure, terminal)) {
            return;
        }
        self.field = Some((secure, terminal));
        let role = if terminal {
            textvn_strategy::IME_FIELD_TERMINAL
        } else {
            0
        };
        if let Some(h) = self.session.host_mut() {
            h.set_field(secure, role, 0, -1, "");
        }
    }

    /// Nhánh của phím hiện tại (chỉ nâng mức).
    pub fn note(&mut self, route: Route) {
        if route > self.route {
            self.route = route;
        }
    }

    /// Mã cũ xoá `del` ký tự / chốt `text` trong phím hiện tại.
    pub fn legacy_sent(&mut self, del: u32, text: &str) {
        self.legacy_del = self.legacy_del.saturating_add(del);
        if self.legacy_commit.len() < 1024 {
            self.legacy_commit.push_str(text);
        }
    }

    /// Mã cũ đổi document NGOÀI phím (timer trợ lý, chuột chọn emoji/gợi ý) ⇒ resync ngay; trong
    /// phím thì [`Self::note`] đã lo.
    pub fn resync_if_idle(&mut self) {
        if !self.in_key {
            self.resync();
        }
    }

    /// Ngoài phím, mã cũ đổi engine/document ⇒ chốt + reset trong session.
    pub fn resync(&mut self) {
        self.resyncs = self.resyncs.saturating_add(1);
        let now = self.now_ms();
        let cmds = self.session.event(SessionEvent::Reset {
            kind: ResetKind::Focus,
            now_ms: now,
        });
        self.mirror(cmds.as_slice());
    }

    /// Mất focus / composition bị app kết thúc.
    pub fn focus_out(&mut self) {
        let cmds = self.session.event(SessionEvent::FocusOut);
        self.mirror(cmds.as_slice());
    }

    fn mirror(&mut self, cmds: &[SessionCommand]) -> Summary {
        let mut sum = Summary::default();
        for c in cmds {
            match c {
                SessionCommand::SetPreedit { text, .. } => self.preedit.clone_from(text),
                SessionCommand::Commit { text } => {
                    self.preedit.clear();
                    sum.commit.push_str(text);
                }
                SessionCommand::DeleteBefore { chars } => {
                    sum.del = sum.del.saturating_add(u32::from(*chars));
                }
                SessionCommand::EatKey => sum.eaten = Some(true),
                SessionCommand::ForwardKey => sum.eaten = Some(false),
                SessionCommand::ModeIndicator { vi_on } => self.vi_on = Some(*vi_on),
                _ => {}
            }
        }
        sum
    }

    /// Key-down (`ch` = ký tự in được hoặc 0) + kết quả mã cũ.
    pub fn key_down(&mut self, vk: u32, ch: u32, mods: u32, legacy: &Legacy<'_>) {
        self.last_up = None;
        let now = self.now_ms();
        self.finish_key(
            SessionEvent::KeyDown {
                vk,
                ch,
                mods,
                now_ms: now,
            },
            true,
            legacy,
        );
    }

    /// Key-up + kết quả mã cũ. Trùng key-up (pha test rồi pha thật) ⇒ bỏ.
    pub fn key_up(&mut self, vk: u32, mods: u32, legacy: &Legacy<'_>) {
        if self.last_up == Some(vk) {
            return;
        }
        self.last_up = Some(vk);
        let now = self.now_ms();
        self.finish_key(
            SessionEvent::KeyUp {
                vk,
                mods,
                now_ms: now,
            },
            false,
            legacy,
        );
    }

    fn finish_key(&mut self, ev: SessionEvent<'_>, down: bool, legacy: &Legacy<'_>) {
        self.in_key = false;
        match self.route {
            Route::Skip => return,
            Route::Resync => {
                self.resync();
                return;
            }
            Route::Feed | Route::FeedResync => {}
        }
        let cmds = self.session.event(ev);
        let sum = self.mirror(cmds.as_slice());
        if self.route == Route::FeedResync {
            self.resync();
            return;
        }
        self.keys = self.keys.saturating_add(1);
        if self.keys == 1 {
            self.log("SF-SO shadow comparing keys");
        }
        let comp: String = legacy.comp_after.iter().collect();
        let mut fields: Vec<&str> = Vec::new();
        if down && sum.eaten != Some(legacy.eaten) {
            fields.push("eaten");
        }
        if sum.del != self.legacy_del {
            fields.push("delete");
        }
        if sum.commit != self.legacy_commit {
            fields.push("commit");
        }
        if self.preedit != comp {
            fields.push("preedit");
        }
        if self.vi_on != Some(legacy.vi_on_after) {
            fields.push("mode");
        }
        if fields.is_empty() {
            return;
        }
        self.mismatches = self.mismatches.saturating_add(1);
        // G8: chỉ tên trường + số đếm.
        self.log(&format!(
            "SF-SO shadow mismatch {} fields={} (keys {}, total {})",
            if down { "keydown" } else { "keyup" },
            fields.join(","),
            self.keys,
            self.mismatches
        ));
        self.resync();
    }
}

impl Drop for EngineShadow {
    fn drop(&mut self) {
        self.log(&format!(
            "SF-SO shadow summary keys={} mismatches={} resyncs={}",
            self.keys, self.mismatches, self.resyncs
        ));
    }
}

#[derive(Debug, Default)]
struct Summary {
    eaten: Option<bool>,
    del: u32,
    commit: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Vòng lặp "TSF cũ" thu nhỏ: planner TSF dùng chung + cổng chord/Mode EN của `key_event.rs`.
    struct Legacy0 {
        engine: textvn_core::Engine,
        comp: Vec<char>,
        vi: bool,
    }

    fn step(o: &textvn_core::Outcome) -> textvn_session::compose::EngineStep {
        textvn_session::pipeline::step_from_outcome(o)
    }

    fn legacy_down(l: &mut Legacy0, sh: &mut EngineShadow, vk: u32, ch: char, mods: u32) {
        use textvn_session::compose::{plan_key, text_after, KeyKind};
        sh.begin(l.vi, false);
        let chord = mods & 0x6 != 0 && !(vk == 0x20 && mods == 0x2);
        let eaten = if vk == 0x20 && mods == 0x3 {
            // Ctrl+Shift+Space: toggle_vietnamese ⇒ end_composition + reset_engine.
            let c: String = l.comp.drain(..).collect();
            sh.legacy_sent(0, &c);
            l.engine.reset();
            l.vi = !l.vi;
            l.engine.set_context(textvn_core::Context {
                enabled: l.vi,
                hint: -1,
                ..Default::default()
            });
            true
        } else if chord || !l.vi {
            let c: String = l.comp.drain(..).collect();
            sh.legacy_sent(0, &c);
            l.engine.reset();
            false
        } else {
            let key = KeyKind::classify_with_mods(vk, ch as u32, mods);
            let o = l.engine.key(&textvn_core::keymap::KeyEvent {
                vk,
                ch: key.engine_ch(),
                mods,
                key_down: true,
                is_repeat: false,
                is_injected: false,
            });
            let plan = plan_key(&l.comp, key, &step(&o));
            if plan.delete_before > 0 {
                sh.legacy_sent(u32::from(plan.delete_before), "");
            }
            let after = text_after(&l.comp, &plan);
            if plan.end {
                let c: String = plan
                    .text
                    .clone()
                    .unwrap_or_else(|| l.comp.clone())
                    .iter()
                    .collect();
                sh.legacy_sent(0, &c);
                l.comp.clear();
            } else {
                l.comp = after;
            }
            if plan.reset_engine {
                l.engine.reset();
            }
            plan.eaten
        };
        let comp = l.comp.clone();
        sh.key_down(
            vk,
            ch as u32,
            mods,
            &Legacy {
                eaten,
                comp_after: &comp,
                vi_on_after: l.vi,
            },
        );
    }

    fn legacy_up(l: &mut Legacy0, sh: &mut EngineShadow, vk: u32) {
        sh.begin(l.vi, false);
        let comp = l.comp.clone();
        sh.key_up(
            vk,
            0,
            &Legacy {
                eaten: false,
                comp_after: &comp,
                vi_on_after: l.vi,
            },
        );
    }

    fn type_str(l: &mut Legacy0, sh: &mut EngineShadow, s: &str, now: &mut u64) {
        for c in s.chars() {
            let vk = if c == ' ' {
                0x20
            } else {
                c.to_ascii_uppercase() as u32
            };
            *now += 100;
            sh.set_now_ms(*now);
            legacy_down(l, sh, vk, c, 0);
            *now += 50;
            sh.set_now_ms(*now);
            legacy_up(l, sh, vk);
        }
    }

    #[test]
    fn tsf_engine_shadow_matches_small_legacy_loop() {
        let mut sh = EngineShadow::new(Some(r#"{"config_version":1}"#), None);
        let mut l = Legacy0 {
            engine: textvn_core::Engine::new(textvn_session::engine_opts::options_from_config(
                textvn_config::parse_config(r#"{"config_version":1}"#).unwrap(),
            )),
            comp: Vec::new(),
            vi: true,
        };
        l.engine.set_context(textvn_core::Context {
            enabled: true,
            hint: -1,
            ..Default::default()
        });
        let mut now = 1_000u64;
        type_str(&mut l, &mut sh, "vieetj tieengs ", &mut now);
        type_str(&mut l, &mut sh, "abc", &mut now);
        now += 100;
        sh.set_now_ms(now);
        legacy_down(&mut l, &mut sh, 0x43, 'c', 0x2); // Ctrl+C
        type_str(&mut l, &mut sh, "vie", &mut now);
        now += 100;
        sh.set_now_ms(now);
        legacy_down(&mut l, &mut sh, 0x20, ' ', 0x3); // Ctrl+Shift+Space
        type_str(&mut l, &mut sh, "aa ", &mut now);
        assert!(sh.keys > 30, "{sh:?}");
        assert_eq!(sh.mismatches, 0, "{sh:?}");

        // Gate có răng: mã cũ khai sai ⇒ đếm lệch, rồi resync.
        let before = sh.mismatches;
        sh.begin(l.vi, false);
        sh.key_down(
            0x41,
            'a' as u32,
            0,
            &Legacy {
                eaten: true,
                comp_after: &[],
                vi_on_after: !l.vi,
            },
        );
        assert_eq!(sh.mismatches, before + 1);
        // SKIP không so; RESYNC đếm resync.
        let (keys, rs) = (sh.keys, sh.resyncs);
        sh.begin(l.vi, false);
        sh.note(Route::Skip);
        sh.key_down(
            0x41,
            'a' as u32,
            0,
            &Legacy {
                eaten: true,
                comp_after: &[],
                vi_on_after: l.vi,
            },
        );
        sh.begin(l.vi, false);
        sh.note(Route::Resync);
        sh.note(Route::Feed); // không hạ mức
        sh.key_down(
            0x41,
            'a' as u32,
            0,
            &Legacy {
                eaten: true,
                comp_after: &[],
                vi_on_after: l.vi,
            },
        );
        assert_eq!((sh.keys, sh.resyncs), (keys, rs + 1));
        // Key-up trùng (pha test + pha thật) chỉ đưa một lần.
        let k = sh.keys;
        let comp: Vec<char> = Vec::new();
        let lg = Legacy {
            eaten: false,
            comp_after: &comp,
            vi_on_after: l.vi,
        };
        sh.begin(l.vi, false);
        sh.key_up(0x5A, 0, &lg);
        sh.key_up(0x5A, 0, &lg);
        assert_eq!(sh.keys, k + 1);
    }
}
