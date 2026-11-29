// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-SO pha 2c (TSF): session CÓ engine chạy song song mã cũ khi `TEXTVN_SESSION_SHADOW=1`
//! (CI/dev). Bộ so là MỘT nguồn cho 3 OS — `textvn_session::shadow` (SF-10, G22); file này chỉ là
//! lớp mỏng của TSF: đồng hồ (`Instant`), ghi log `TEXTVN_SESSION_SHADOW_LOG`, và kiểu `Legacy` theo
//! `comp_text: &[char]` của TSF.
//!
//! Session nhận đúng những phím TIP sẽ đưa cho nó khi thay mã cũ: mọi key-down qua `handle_key` và
//! key-up qua `handle_key_up`, trừ phím đã bị nhánh RIÊNG của adapter tiêu thụ (overlay trợ lý, bảng
//! Emoji, chuyển mã, phím tắt Math, ô do hook sở hữu…). Móc chữ đã xoá/chốt ở `apply_plan`,
//! `finish`, `end_composition`. Lệch ⇒ ghi TÊN trường + số đếm (G8: không bao giờ chữ).

use std::io::Write as _;

pub use textvn_session::shadow::Route;
use textvn_session::shadow::{self, ShadowPolicy};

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
    inner: shadow::EngineShadow,
    origin: std::time::Instant,
    now_override_ms: Option<u64>,
    log_path: Option<std::path::PathBuf>,
}

impl std::ops::Deref for EngineShadow {
    type Target = shadow::EngineShadow;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl std::fmt::Debug for EngineShadow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // G8: không in chữ.
        self.inner.fmt(f)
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
        #[cfg_attr(not(windows), allow(unused_mut))]
        let mut s = Self::new(config_json, log);
        // SF-11 (2b-5): bóng kiểm câu bằng CÙNG bộ kiểm chính tả OS của Trợ lý mã cũ.
        #[cfg(windows)]
        if let Some(p) = crate::os_spell::WinSpell::provider_ptr() {
            // SAFETY: `provider_ptr` trỏ provider tĩnh sống suốt tiến trình.
            let provider = unsafe { *p };
            s.inner.set_assist_dictionary(Some(std::sync::Arc::new(
                textvn_ffi::SharedSpellProvider(textvn_ffi::CSpellProvider::new(provider)),
            )));
        }
        s.log("SF-SO shadow on (session engine, TSF)");
        Some(s)
    }

    /// Bật bất kể env (test).
    #[must_use]
    pub fn new(config_json: Option<&str>, log_path: Option<std::path::PathBuf>) -> Self {
        Self {
            inner: shadow::EngineShadow::new(ShadowPolicy::Tsf, config_json),
            origin: std::time::Instant::now(),
            now_override_ms: None,
            log_path,
        }
    }

    /// Test: thay đồng hồ đơn điệu.
    pub fn set_now_ms(&mut self, now: u64) {
        self.now_override_ms = Some(now);
    }

    fn tick(&mut self) {
        let now = self.now_override_ms.unwrap_or_else(|| {
            u64::try_from(self.origin.elapsed().as_millis()).unwrap_or(u64::MAX)
        });
        self.inner.set_now_ms(now);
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
        self.inner.reload_config(config_json);
    }

    /// Đầu phím: đồng bộ chế độ Việt/Anh và ô terminal; xoá nhật ký mã cũ.
    pub fn begin(&mut self, vi_on: bool, terminal: bool) {
        self.inner.begin(vi_on);
        self.inner.set_field(false, terminal);
    }

    /// Ô secure/terminal mã cũ vừa đo (gate S3 đọc lại ở mỗi phím).
    pub fn set_field(&mut self, secure: bool, terminal: bool) {
        self.inner.set_field(secure, terminal);
    }

    /// Nhánh của phím hiện tại (chỉ nâng mức).
    pub fn note(&mut self, route: Route) {
        self.inner.note(route);
    }

    /// Mã cũ xoá `del` ký tự / chốt `text` trong phím hiện tại.
    pub fn legacy_sent(&mut self, del: u32, text: &str) {
        self.inner.legacy_sent(del, text);
    }

    /// SF-11 (2b-5): timer dừng gõ của mã cũ nhảy — `legacy` = (mã `IME_ASSIST_KIND_*`, đầu, cuối) mã cũ
    /// kiểm ra; so với lần kiểm của session, ghi TÊN trường khi lệch (G8).
    pub fn assist_idle(&mut self, legacy: &[(u32, usize, usize)]) {
        let theirs: Vec<(textvn_assist::IssueKind, usize, usize)> = legacy
            .iter()
            .filter_map(|&(k, a, b)| Some((textvn_ffi::issue_kind_from_wire(k)?, a, b)))
            .collect();
        if let Some(mask) = self.inner.assist_idle(&theirs) {
            if mask != 0 {
                self.log(&format!(
                    "SF-SO shadow mismatch idle fields={} (keys {}, total {})",
                    shadow::field_names(mask),
                    self.inner.keys,
                    self.inner.mismatches
                ));
            }
        }
    }

    /// Mã cũ vừa vẽ lại chữ mờ (`update_ghost`): `peek` của engine cũ + cổng đã đo (SF-10 mục 2).
    pub fn legacy_ghost(&mut self, peek: Option<&str>, gates: u32) {
        self.inner.legacy_ghost(peek, gates);
    }

    /// Mã cũ đổi document NGOÀI phím ⇒ resync ngay; trong phím thì [`Self::note`] đã lo.
    pub fn resync_if_idle(&mut self) {
        self.tick();
        self.inner.resync_if_idle();
    }

    /// Ngoài phím, mã cũ đổi engine/document ⇒ chốt + reset trong session.
    pub fn resync(&mut self) {
        self.tick();
        self.inner.resync();
    }

    /// Mất focus / composition bị app kết thúc.
    pub fn focus_out(&mut self) {
        self.inner.focus_out();
    }

    /// Key-down (`ch` = ký tự in được hoặc 0) + kết quả mã cũ.
    pub fn key_down(&mut self, vk: u32, ch: u32, mods: u32, legacy: &Legacy<'_>) {
        self.tick();
        let comp: String = legacy.comp_after.iter().collect();
        let r = self
            .inner
            .key_down(vk, ch, mods, &Self::shared(legacy, &comp));
        self.report(r, true);
    }

    /// Key-up + kết quả mã cũ. Trùng key-up (pha test rồi pha thật) ⇒ bỏ.
    pub fn key_up(&mut self, vk: u32, mods: u32, legacy: &Legacy<'_>) {
        self.tick();
        let comp: String = legacy.comp_after.iter().collect();
        let r = self.inner.key_up(vk, mods, &Self::shared(legacy, &comp));
        self.report(r, false);
    }

    fn shared<'a>(legacy: &Legacy<'_>, comp: &'a str) -> shadow::Legacy<'a> {
        shadow::Legacy {
            eaten: legacy.eaten,
            preedit: comp,
            vi_on_after: legacy.vi_on_after,
        }
    }

    fn report(&self, r: Option<u32>, down: bool) {
        let Some(mask) = r else { return };
        if self.inner.keys == 1 {
            self.log("SF-SO shadow comparing keys");
        }
        if mask == 0 {
            return;
        }
        // G8: chỉ tên trường + số đếm.
        self.log(&format!(
            "SF-SO shadow mismatch {} fields={} (keys {}, total {})",
            if down { "keydown" } else { "keyup" },
            shadow::field_names(mask),
            self.inner.keys,
            self.inner.mismatches
        ));
    }
}

impl Drop for EngineShadow {
    fn drop(&mut self) {
        self.log(&format!(
            "SF-SO shadow summary keys={} mismatches={} resyncs={}",
            self.inner.keys, self.inner.mismatches, self.inner.resyncs
        ));
    }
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
