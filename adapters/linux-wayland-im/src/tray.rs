// SPDX-License-Identifier: GPL-3.0-or-later
//! WL-2 — IM Wayland theo KHAY như IBus/Fcitx5: chế độ Việt/Anh + công tắc Trợ lý từ `state.json` và IPC
//! (`StateUpdate`/`Snapshot`), nạp lại `config.json` khi khay báo `ConfigReload` hoặc tệp đổi. Trước WL-2 IM
//! Wayland không đọc khay: tắt tiếng Việt / tắt Trợ lý ở khay không có tác dụng trên Sway/labwc/Hyprland.
//!
//! G22 — không nghiệp vụ riêng: trạng thái khay = [`IpcClientState`] (CÙNG máy trạng thái của TSF / C ABI /
//! IMK), đọc/ghi `state.json` = [`SettingsDoc`] (CÙNG nguồn của `ime_settings_*`), áp vào session bằng
//! `SessionEvent::Ipc(ToggleViEn "*" / "assist")` (session là nơi DUY NHẤT quyết định chế độ & Trợ lý).
//! Phần thuần ở đây test được trên mọi OS; vận chuyển socket nằm ở `wl` (Linux). G8: không chữ gõ nào đi qua.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::SystemTime;

use textvn_config::{DocKind, SettingsDoc};
use textvn_ipc::client::{IpcClientState, ASSIST_APP_ID, GLOBAL_APP_ID};
use textvn_ipc::Message;

/// Khoá `state.json` (cùng khoá `lc_state_*` của IBus/Fcitx5).
pub const STATE_KEY_VI: &str = "global_enabled";
/// Khoá `state.json` của công tắc Trợ lý.
pub const STATE_KEY_ASSIST: &str = "assist_enabled";

/// Dấu tệp (độ dài + mtime) — đổi ⇒ đọc lại (như `lc_state_sync`: một `stat`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    len: u64,
    modified: Option<SystemTime>,
}

/// Dấu hiện tại của `path` (`None` = không có tệp thường).
#[must_use]
pub fn stamp(path: &Path) -> Option<Stamp> {
    let m = std::fs::metadata(path)
        .ok()
        .filter(std::fs::Metadata::is_file)?;
    Some(Stamp {
        len: m.len(),
        modified: m.modified().ok(),
    })
}

/// `state.json` ⇒ bản đồ trạng thái kiểu IPC (`"*"`, `"assist"`) — khoá thiếu thì không đưa vào.
#[must_use]
pub fn state_map(doc: &SettingsDoc) -> BTreeMap<String, bool> {
    let mut m = BTreeMap::new();
    if let Some(v) = doc.get_bool(STATE_KEY_VI) {
        m.insert(GLOBAL_APP_ID.to_owned(), v);
    }
    if let Some(v) = doc.get_bool(STATE_KEY_ASSIST) {
        m.insert(ASSIST_APP_ID.to_owned(), v);
    }
    m
}

/// Bắt tay với khay (như `lc_ipc_client`): `Hello` → `Subscribe` → `GetSnapshot`, nối thành một lần ghi.
#[must_use]
pub fn handshake(pid: u32) -> Vec<u8> {
    let mut out = Vec::new();
    for m in [
        Message::Hello {
            pid,
            abi: 1,
            version: env!("CARGO_PKG_VERSION").to_owned(),
        },
        Message::Subscribe { pid },
        Message::GetSnapshot,
    ] {
        if let Ok(f) = textvn_ipc::encode_frame(&m) {
            out.extend_from_slice(&f);
        }
    }
    out
}

/// Ghi một khoá bool vào `state.json` (giữ các khoá khác) — như `lc_state_write_enabled`.
///
/// # Errors
/// Lỗi ghi tệp.
pub fn write_state_bool(path: &Path, key: &str, on: bool) -> Result<(), textvn_config::DocError> {
    let mut doc = SettingsDoc::load(path, DocKind::State);
    doc.set_bool(key, on)?;
    doc.save(path)
}

/// Đồng bộ khay → session của IM Wayland.
#[derive(Debug)]
pub struct TraySync {
    client: IpcClientState,
    /// (Việt, Trợ lý) đã đưa vào session gần nhất (`None` = chưa đưa lần nào).
    fed: Option<(bool, bool)>,
    state_stamp: Option<Stamp>,
    config_stamp: Option<Stamp>,
}

impl Default for TraySync {
    fn default() -> Self {
        Self::new()
    }
}

impl TraySync {
    /// Mặc định như khay chưa trả lời: tiếng Việt bật, Trợ lý bật (theo `IpcClientState`).
    #[must_use]
    pub fn new() -> Self {
        Self {
            client: IpcClientState::new(""),
            fed: None,
            state_stamp: None,
            config_stamp: None,
        }
    }

    /// (Việt, Trợ lý) hiệu lực theo khay.
    #[must_use]
    pub fn effective(&self) -> (bool, bool) {
        (self.client.is_enabled(), self.client.is_assist_enabled())
    }

    /// Áp nội dung `state.json`.
    pub fn apply_state_json(&mut self, json: &str) {
        let doc = SettingsDoc::from_json(json, DocKind::State);
        let _ = self.client.apply_states(&state_map(&doc));
    }

    /// Áp một message từ khay; `true` = khay báo config đổi (IM phải nạp lại `config.json`).
    pub fn apply_ipc(&mut self, msg: &Message) -> bool {
        self.client
            .apply_message(msg)
            .config_version_changed
            .is_some()
    }

    /// Chế độ đổi NGAY trong session (phím tắt Việt/Anh) — ghi nhận để không đẩy ngược lại session.
    pub fn local_vi(&mut self, vi_on: bool) {
        self.client.set_local_global(vi_on);
        if let Some(f) = self.fed.as_mut() {
            f.0 = vi_on;
        }
    }

    /// Sự kiện cần đưa vào session (`SessionEvent::Ipc`) để session theo khay — chỉ phần ĐỔI so với lần
    /// trước; lần đầu đưa cả hai (session mới dựng mặc định bật).
    pub fn session_events(&mut self) -> Vec<Message> {
        let now = self.effective();
        let prev = self.fed;
        self.fed = Some(now);
        let mut out = Vec::new();
        if prev.map(|p| p.0) != Some(now.0) {
            out.push(Message::ToggleViEn {
                app_id: GLOBAL_APP_ID.to_owned(),
                enabled: now.0,
            });
        }
        if prev.map(|p| p.1) != Some(now.1) {
            out.push(Message::ToggleViEn {
                app_id: ASSIST_APP_ID.to_owned(),
                enabled: now.1,
            });
        }
        out
    }

    /// Session mới dựng (focus mới) ⇒ lần kế đưa lại toàn bộ trạng thái.
    pub fn session_reset(&mut self) {
        self.fed = None;
    }

    /// `state.json` đổi kể từ lần trước ⇒ đọc và áp; `true` nếu đã áp.
    pub fn poll_state(&mut self, path: &Path) -> bool {
        let now = stamp(path);
        if now.is_none() || now == self.state_stamp {
            return false;
        }
        self.state_stamp = now;
        match std::fs::read_to_string(path) {
            Ok(text) => {
                self.apply_state_json(&text);
                true
            }
            Err(_) => false,
        }
    }

    /// IM vừa tự ghi `state.json` ⇒ "hấp thụ" lần ghi (như `lc_state_sync` sau `lc_state_write_enabled`).
    pub fn absorb_state_write(&mut self, path: &Path) {
        self.state_stamp = stamp(path);
    }

    /// `config.json` đổi kể từ lần trước (lần đầu chỉ ghi dấu, không báo).
    pub fn poll_config(&mut self, path: &Path) -> bool {
        let now = stamp(path);
        let first = self.config_stamp.is_none();
        let changed = now != self.config_stamp;
        self.config_stamp = now;
        changed && !first
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("textvn-wl2-{}-{name}", std::process::id()));
        let _ = std::fs::create_dir_all(&d);
        d.join("state.json")
    }

    #[test]
    fn wl2_lan_dau_dua_ca_hai_sau_do_chi_phan_doi() {
        let mut t = TraySync::new();
        let first = t.session_events();
        assert_eq!(first.len(), 2, "{first:?}");
        assert!(t.session_events().is_empty(), "không đổi ⇒ không gửi lại");
        t.apply_state_json(r#"{"global_enabled":false,"apps":{}}"#);
        assert_eq!(
            t.session_events(),
            vec![Message::ToggleViEn {
                app_id: "*".into(),
                enabled: false
            }]
        );
        t.apply_state_json(r#"{"global_enabled":false,"assist_enabled":false}"#);
        assert_eq!(
            t.session_events(),
            vec![Message::ToggleViEn {
                app_id: "assist".into(),
                enabled: false
            }]
        );
        t.session_reset();
        assert_eq!(t.session_events().len(), 2, "session mới ⇒ đưa lại cả hai");
    }

    #[test]
    fn wl2_ipc_state_update_snapshot_va_config_reload() {
        let mut t = TraySync::new();
        let _ = t.session_events();
        assert!(!t.apply_ipc(&Message::StateUpdate {
            app_id: "assist".into(),
            enabled: false,
            version: 0
        }));
        assert_eq!(t.effective(), (true, false));
        let mut state = BTreeMap::new();
        state.insert("*".to_owned(), false);
        state.insert("assist".to_owned(), true);
        assert!(t.apply_ipc(&Message::Snapshot {
            config_version: 7,
            state,
            appdb_version: 0,
            channel: String::new()
        }));
        assert_eq!(t.effective(), (false, true));
        // Đưa vào session lần trước là (Việt, Trợ lý) = (bật, bật) ⇒ chỉ chế độ Việt đổi.
        assert_eq!(
            t.session_events(),
            vec![Message::ToggleViEn {
                app_id: "*".into(),
                enabled: false
            }]
        );
        assert!(t.apply_ipc(&Message::ConfigReload { version: 8 }));
        assert!(
            !t.apply_ipc(&Message::ConfigReload { version: 8 }),
            "cùng version"
        );
    }

    #[test]
    fn wl2_phim_tat_trong_session_khong_bi_day_nguoc() {
        let mut t = TraySync::new();
        let _ = t.session_events();
        t.local_vi(false);
        assert!(t.session_events().is_empty(), "session đã tự đổi");
        assert_eq!(t.effective(), (false, true));
    }

    #[test]
    fn wl2_poll_state_ghi_doc_va_hap_thu() {
        let p = tmp("state");
        let _ = std::fs::remove_file(&p);
        let mut t = TraySync::new();
        assert!(!t.poll_state(&p), "chưa có tệp");
        write_state_bool(&p, STATE_KEY_VI, false).expect("ghi");
        assert!(t.poll_state(&p));
        assert_eq!(t.effective(), (false, true));
        assert!(!t.poll_state(&p), "không đổi");
        // IM tự ghi (phím tắt) rồi hấp thụ ⇒ không đọc lại.
        write_state_bool(&p, STATE_KEY_ASSIST, false).expect("ghi");
        t.absorb_state_write(&p);
        assert!(!t.poll_state(&p));
        // Ghi giữ khoá khác.
        let doc = SettingsDoc::load(&p, DocKind::State);
        assert_eq!(doc.get_bool(STATE_KEY_VI), Some(false));
        assert_eq!(doc.get_bool(STATE_KEY_ASSIST), Some(false));
        // E183: xoá cả thư mục theo pid, không để lại rác trong %TEMP% mỗi lần chạy test.
        let _ = std::fs::remove_dir_all(p.parent().expect("thư mục tạm"));
    }

    #[test]
    fn wl2_bat_tay_ba_frame_giai_ma_duoc() {
        let bytes = handshake(42);
        let mut fb = textvn_ipc::client::FrameBuffer::new();
        fb.push(&bytes);
        let mut got = Vec::new();
        while let Ok(Some(m)) = fb.next_frame() {
            got.push(m);
        }
        assert_eq!(got.len(), 3, "{got:?}");
        assert!(matches!(got[0], Message::Hello { pid: 42, .. }));
        assert_eq!(got[1], Message::Subscribe { pid: 42 });
        assert_eq!(got[2], Message::GetSnapshot);
    }
}
