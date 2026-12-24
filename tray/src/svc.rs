// SPDX-License-Identifier: GPL-3.0-or-later
//! Service layer quản lý State & Config in-process cho TextVN Tray (P1-4 §1/§2).
//!
//! Một nguồn sự thật duy nhất (Single Source of Truth) cho file `%APPDATA%\TextVN\{config.json, state.json}`.
//! Các thao tác cập nhật cấu hình và trạng thái per-app đi qua đây, được ghi nguyên tử (atomic write qua file tạm)
//! và tăng version đơn điệu để broadcast tới các TSF TIP và Hook qua IPC.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use textvn_config::{
    AssistAutoFix, AssistMode, Config, DiacriticStyle, DocError, DocKind, MathOutputMode, Method,
    SettingsDoc,
};

/// Dữ liệu trạng thái bật/tắt gõ per-app lưu trong `state.json`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct StateData {
    pub global_enabled: bool,
    pub apps: BTreeMap<String, bool>,
    /// Phiên bản app ghi state lần trước — đổi phiên bản = kích hoạt migration
    /// dọn dữ liệu cũ (báo cáo chủ repo 0.2.9: "cập nhật app mới vẫn bị app cũ
    /// ảnh hưởng"). `#[serde(default)]` để state.json cũ không có nhãn vẫn đọc được.
    #[serde(default)]
    pub last_version: String,
    /// Trạng thái bật/tắt của Trợ lý ngữ pháp (D20 kill-switch).
    /// Mặc định BẬT (vòng 26 — theo mặc định `assist.mode = highlight`);
    /// người dùng từng tắt (state.json có `false` tường minh) giữ nguyên tắt.
    #[serde(default = "default_assist_enabled")]
    pub assist_enabled: bool,
    /// Vòng 29: migration MỘT LẦN cho kill-switch. Bản ≤0.2.37 ghi
    /// `assist_enabled: false` theo DEFAULT CŨ vào state.json; người đã chạy
    /// 0.2.38–0.2.40 giữ `false` mãi (last_version đã ≥0.2.38 nên so version
    /// không bắt được — audit F1). Flag này=false và assist=false ⇒ bật lại
    /// đúng 1 lần rồi ghi flag; sau đó mọi lần tắt là ý người dùng.
    #[serde(default)]
    pub assist_default_on: bool,
}

fn default_assist_enabled() -> bool {
    true
}

pub struct SvcManager {
    config_dir: PathBuf,
    config: RwLock<Config>,
    state: RwLock<StateData>,
    config_version: AtomicU64,
    state_version: AtomicU64,
    /// TG-02: khoá ghi state.json + version của bản đã ghi gần nhất. Mọi lần ghi đi qua đây nên bản cũ
    /// (chụp trước) không bao giờ đè bản mới hơn đã ghi.
    state_persist: Mutex<u64>,
    /// Đổi phiên bản lúc khởi động này → đăng ký TSF được unregister+register lại.
    version_migrated: std::sync::atomic::AtomicBool,
    /// Tray chưa từng chạy cho tài khoản này (chưa có `state.json`).
    first_run: bool,
    previous_version: Option<String>,
    /// Số đo Dream RSI đang gom chờ ghi + mốc bắt đầu gom (`style_merge`, ≤ 1 lần ghi / 60 s).
    /// E101: thuộc ĐÚNG `SvcManager` sẽ ghi nó — trước đây là `static` toàn tiến trình nên một
    /// `SvcManager` khác (test song song cùng binary) trộn số đo vào file của manager này.
    rsi_pending: Mutex<(textvn_config::RsiTotals, Option<std::time::Instant>)>,
}

impl SvcManager {
    /// Khởi tạo service manager với đường dẫn thư mục cấu hình (mặc định `%APPDATA%\TextVN`).
    pub fn new(config_dir: Option<PathBuf>) -> Arc<Self> {
        let dir = config_dir.unwrap_or_else(default_config_dir);
        let _ = fs::create_dir_all(&dir);

        let config_file = dir.join("config.json");
        // Đọc qua SettingsDoc: file hỏng không bị ghi đè mất mà được sao lưu `.bak` ở lần
        // lưu đầu; khoá lạ (hotkeys, …) được giữ nguyên khi tray ghi lại.
        let mut doc = SettingsDoc::load(&config_file, DocKind::Config);
        // ENT-POLICY-1 (E171): áp defaults + locked ngay lúc khởi động tray.
        let initial_config = textvn_config::policy::effective_config(Some(&doc.to_json()))
            .unwrap_or_else(|_| textvn_config::policy::effective_config(None).unwrap_or_default());
        if !config_file.exists() || doc.was_corrupt() {
            // AUDIT-110: KHÔNG ghi đủ mọi khoá mặc định — tệp chỉ có khoá người dùng thật sự đặt, để "mặc định
            // của công ty" (`policy.defaults`) còn áp được cho các mục người dùng chưa đụng tới.
            let _ = doc.save(&config_file);
        }

        let state_file = dir.join("state.json");
        // R2-25: lần đầu tray chạy cho TÀI KHOẢN này (bản cài cho mọi người dùng tự khởi
        // động qua HKLM Run ở tài khoản khác) → caller đăng ký TSF per-user một lần.
        let first_run = !state_file.exists();
        let mut initial_state = if state_file.exists() {
            textvn_config::doc::read_text(&state_file)
                .ok()
                .and_then(|s| serde_json::from_str::<StateData>(&s).ok())
                .unwrap_or_else(|| {
                    // E230: bên dưới sẽ ghi lại tệp này ⇒ giữ bản cũ (danh sách bật/tắt theo ứng dụng) thành `.bak`.
                    let _ = fs::rename(&state_file, dir.join("state.json.bak"));
                    StateData {
                        global_enabled: true,
                        apps: BTreeMap::new(),
                        last_version: String::new(),
                        assist_enabled: true,
                        assist_default_on: true,
                    }
                })
        } else {
            let default_state = StateData {
                global_enabled: true,
                apps: BTreeMap::new(),
                last_version: String::new(),
                assist_enabled: true,
                assist_default_on: true,
            };
            if let Ok(json) = serde_json::to_string_pretty(&default_state) {
                let _ = atomic_write_file(&state_file, json.as_bytes());
            }
            default_state
        };

        // ---- Nâng cấp phiên bản ----
        // CR-20/R2-33: bản 0.2.10–0.2.27 reset MỌI tuỳ chọn gõ (kiểu gõ, bảng mã…) và
        // override theo app ở MỖI lần cập nhật — người dùng VNI phải chọn lại sau mỗi bản.
        // Lệch schema đã được `parse_config` (giá trị thiếu/lạ → mặc định) và SettingsDoc
        // (giữ khoá lạ, sao lưu file hỏng) xử lý, nên nâng cấp GIỮ NGUYÊN lựa chọn của
        // người dùng; chỉ nhãn phiên bản đổi. Đăng ký TSF chỉ ghi lại nếu đã lệch.
        let current_version = env!("CARGO_PKG_VERSION");
        let version_migrated =
            !initial_state.last_version.is_empty() && initial_state.last_version != current_version;
        let previous_version =
            (!initial_state.last_version.is_empty()).then(|| initial_state.last_version.clone());
        // Vòng 29 (migration kill-switch — audit F1): bản ≤0.2.37 ghi
        // `assist_enabled: false` theo DEFAULT CŨ; ai đã chạy 0.2.38–0.2.40
        // giữ false mãi (last_version ≥ 0.2.38 ⇒ so version KHÔNG bắt được).
        // Flag persisted: đúng 1 lần bật lại; tắt sau đó là ý người dùng.
        if !initial_state.assist_default_on && !initial_state.assist_enabled {
            initial_state.assist_enabled = true;
        }
        initial_state.assist_default_on = true;
        initial_state.last_version = current_version.to_string();
        let state_json = serde_json::to_string_pretty(&initial_state).ok();
        if let Some(json) = &state_json {
            // Ghi lại state (nhãn phiên bản mới + state reset) một cách atomic.
            let _ = atomic_write_file(&state_file, json.as_bytes());
        }
        // R2-26 + E171: bản sao cho tiến trình sandbox (không đọc được ProgramData/policy.json)
        // nên phải chứa `defaults` + `locked` từ `display_json`.
        let displayed = textvn_config::policy::display_json(
            &doc.to_json(),
            textvn_config::policy::machine_policy(),
        );
        // E230: chưa đọc được tệp thật ⇒ giữ bản sao đang có, không thay bằng mặc định.
        let mirrored = (!doc.is_unreadable()).then_some(displayed.as_str());
        if let Err(e) = crate::sandbox_mirror::write_mirror(&dir, mirrored, state_json.as_deref()) {
            eprintln!("TextVN: ghi bản sao sandbox thất bại ({:?})", e.kind());
        }

        Arc::new(Self {
            config_dir: dir,
            config: RwLock::new(initial_config),
            state: RwLock::new(initial_state),
            // R2-31: khởi đầu duy nhất cho MỖI lần tray chạy (TIP chỉ so khác/bằng) —
            // bắt đầu lại từ 1 thì app chạy lâu (TIP giữ version cũ = 1..n) sau khi tray
            // khởi động lại có thể thấy "trùng version" và bỏ lỡ thay đổi cấu hình.
            config_version: AtomicU64::new(session_version_seed()),
            state_version: AtomicU64::new(session_version_seed()),
            state_persist: Mutex::new(0),
            version_migrated: std::sync::atomic::AtomicBool::new(version_migrated),
            first_run,
            previous_version,
            rsi_pending: Mutex::new((textvn_config::RsiTotals::default(), None)),
        })
    }

    /// Bộ gom số đo Dream RSI chưa ghi của manager này (chỉ `style_merge` dùng).
    pub(crate) fn rsi_pending(
        &self,
    ) -> std::sync::MutexGuard<'_, (textvn_config::RsiTotals, Option<std::time::Instant>)> {
        self.rsi_pending.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Lần đầu tray chạy cho tài khoản này (R2-25).
    pub fn first_run(&self) -> bool {
        self.first_run
    }

    /// Phiên bản TextVN chạy lần trước cho tài khoản này (`last_version` trong
    /// `state.json` trước khi ghi đè); `None` = lần đầu hoặc state cũ không có nhãn.
    pub fn previous_version(&self) -> Option<&str> {
        self.previous_version.as_deref()
    }

    /// Đổi phiên bản lúc khởi động này (chỉ để log/chẩn đoán — tuỳ chọn được giữ).
    pub fn version_migrated(&self) -> bool {
        self.version_migrated.load(Ordering::Acquire)
    }

    pub fn config(&self) -> Config {
        self.config
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn config_version(&self) -> u64 {
        self.config_version.load(Ordering::Acquire)
    }

    pub fn state_version(&self) -> u64 {
        self.state_version.load(Ordering::Acquire)
    }

    pub fn is_global_enabled(&self) -> bool {
        self.state
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .global_enabled
    }

    /// R2-28: trạng thái HIỆU LỰC của app — đúng luật TIP (`adapters/windows-tsf`
    /// `ipc_client::is_enabled`): toàn cục AND override (thiếu override = bật). Override
    /// chỉ TẮT riêng được một app; toàn cục đang E thì app nào cũng gõ tiếng Anh.
    pub fn effective_app_enabled(&self, app_id: &str) -> bool {
        let st = self.state.read().unwrap_or_else(|e| e.into_inner());
        effective_enabled(
            st.global_enabled,
            st.apps.get(&app_id.to_lowercase()).copied(),
        )
    }

    /// Override riêng của app (`None` = theo toàn cục).
    pub fn app_override(&self, app_id: &str) -> Option<bool> {
        // R2-114: poison-safe như mọi truy cập khác (A11 bỏ sót chỗ này — menu khay
        // gọi qua đây trong wnd_proc).
        self.state
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .apps
            .get(&app_id.to_lowercase())
            .copied()
    }

    pub fn is_app_enabled(&self, app_id: &str) -> bool {
        let st = self.state.read().unwrap_or_else(|e| e.into_inner());
        // set_app_enabled chuẩn hoá lowercase khi ghi — lookup cũng phải chuẩn
        // hoá, ngược lại "Chrome.EXE" đọc rơi về global và broadcast sai giá trị.
        if let Some(&enabled) = st.apps.get(&app_id.to_lowercase()) {
            enabled
        } else {
            st.global_enabled
        }
    }

    pub fn app_states(&self) -> BTreeMap<String, bool> {
        self.state
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .apps
            .clone()
    }

    /// Đảo trạng thái bật/tắt toàn cục tiếng Việt (WIN-015 / P1-4 §1).
    ///
    /// Chuẩn "lưu xong mới bump" (giống `update_config` — review R3 minor 8):
    /// persist thất bại thì KHÔNG bump version/không broadcast, TSF giữ state cũ
    /// nhất quán giữa RAM và đĩa.
    pub fn toggle_global_enabled(&self) -> (bool, u64) {
        let mut st = self.state.write().unwrap_or_else(|e| e.into_inner());
        st.global_enabled = !st.global_enabled;
        if self.persist_state(&st).is_err() {
            st.global_enabled = !st.global_enabled; // rollback RAM
            eprintln!("TextVN: persist state.json thất bại — giữ state cũ");
            return (st.global_enabled, self.state_version.load(Ordering::SeqCst));
        }
        let next_ver = self.state_version.fetch_add(1, Ordering::SeqCst) + 1;
        (st.global_enabled, next_ver)
    }

    /// TG-02 (E200 vòng 5): đổi chế độ bằng Ctrl+Shift — đổi trong RAM + tăng version NGAY để broadcast
    /// tới hook/TSF không chờ đĩa (CI đo ghi state.json mất tới 281 ms). Gọi `persist_latest_state`
    /// sau broadcast; ghi lỗi thì chế độ đang dùng vẫn giữ (người dùng đã thấy đổi), lần ghi sau bù.
    pub fn toggle_global_enabled_live(&self) -> (bool, u64) {
        let mut st = self.state.write().unwrap_or_else(|e| e.into_inner());
        st.global_enabled = !st.global_enabled;
        let next_ver = self.state_version.fetch_add(1, Ordering::SeqCst) + 1;
        (st.global_enabled, next_ver)
    }

    /// TG-02: ghi bản state MỚI NHẤT xuống đĩa. Chụp dưới khoá đọc rồi thả ngay (không giữ khoá state
    /// khi fsync, nên lần bấm kế không phải chờ); bản chụp cũ hơn bản đã ghi thì bỏ qua.
    pub fn persist_latest_state(&self) -> Result<(), DocError> {
        let (snapshot, ver) = {
            let st = self.state.read().unwrap_or_else(|e| e.into_inner());
            (st.clone(), self.state_version.load(Ordering::SeqCst))
        };
        self.persist_state_at(&snapshot, ver)
    }

    /// Đặt trạng thái bật/tắt cho Trợ lý ngữ pháp (D20 kill-switch 1 bước).
    pub fn set_assist_enabled(&self, enabled: bool) -> (bool, u64) {
        let mut st = self.state.write().unwrap_or_else(|e| e.into_inner());
        let prev = st.assist_enabled;
        st.assist_enabled = enabled;
        if self.persist_state(&st).is_err() {
            st.assist_enabled = prev;
            eprintln!("TextVN: persist state.json thất bại — giữ state cũ");
            return (st.assist_enabled, self.state_version.load(Ordering::SeqCst));
        }
        let next_ver = self.state_version.fetch_add(1, Ordering::SeqCst) + 1;
        (st.assist_enabled, next_ver)
    }

    /// Đảo trạng thái bật/tắt Trợ lý ngữ pháp (D20).
    pub fn toggle_assist_enabled(&self) -> (bool, u64) {
        let current = self.is_assist_enabled();
        self.set_assist_enabled(!current)
    }

    /// Trợ lý ngữ pháp có đang bật hay không (D20).
    pub fn is_assist_enabled(&self) -> bool {
        self.state
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .assist_enabled
    }

    /// Đặt trạng thái bật/tắt riêng cho từng app.
    pub fn set_app_enabled(&self, app_id: &str, enabled: bool) -> u64 {
        let mut st = self.state.write().unwrap_or_else(|e| e.into_inner());
        let prev = st.apps.insert(app_id.to_lowercase(), enabled);
        if self.persist_state(&st).is_err() {
            // rollback RAM theo chuẩn persist-first (review R3 minor 8)
            match prev {
                Some(v) => {
                    st.apps.insert(app_id.to_lowercase(), v);
                }
                None => {
                    st.apps.remove(&app_id.to_lowercase());
                }
            }
            eprintln!("TextVN: persist state.json thất bại — giữ state cũ");
            return self.state_version.load(Ordering::SeqCst);
        }
        self.state_version.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// Đặt trạng thái bật/tắt toàn cục tiếng Việt có giá trị chỉ định.
    pub fn set_global_enabled(&self, enabled: bool) -> (bool, u64) {
        let mut st = self.state.write().unwrap_or_else(|e| e.into_inner());
        let prev = st.global_enabled;
        st.global_enabled = enabled;
        if self.persist_state(&st).is_err() {
            st.global_enabled = prev;
            eprintln!("TextVN: persist state.json thất bại — giữ state cũ");
            return (st.global_enabled, self.state_version.load(Ordering::SeqCst));
        }
        let next_ver = self.state_version.fetch_add(1, Ordering::SeqCst) + 1;
        (st.global_enabled, next_ver)
    }

    /// Ghi config mới trước rồi mới publish trong bộ nhớ/version. Nếu lưu thất bại
    /// (đĩa đầy, ACL, thư mục bị thay bằng file…), UI và TSF phải tiếp tục dùng
    /// cấu hình cũ thay vì báo đã đổi kiểu gõ nhưng engine không thể nạp lại.
    pub fn update_config(&self, f: impl FnOnce(&mut Config)) -> Result<u64, DocError> {
        let mut cfg = self.config.write().unwrap_or_else(|e| e.into_inner());
        let mut candidate = cfg.clone();
        f(&mut candidate);
        let effective = textvn_config::policy::effective_from_config(
            &candidate,
            textvn_config::policy::machine_policy(),
        );
        self.persist_config(&cfg, &effective)?;
        *cfg = effective;
        let next_ver = self.config_version.fetch_add(1, Ordering::SeqCst) + 1;
        Ok(next_ver)
    }

    /// Đổi kiểu gõ (Telex, VNI, VIQR, Telex đơn giản) (P1-4 §1).
    pub fn set_method(&self, method: Method) -> Result<u64, DocError> {
        if textvn_config::policy::machine_policy().is_locked("method") {
            return Err(DocError::BadValue);
        }
        self.update_config(|c| c.method = method)
    }

    /// Đổi kiểu bỏ dấu (mới `hoà` / cũ `hòa`).
    pub fn set_diacritic_style(&self, style: DiacriticStyle) -> Result<u64, DocError> {
        if textvn_config::policy::machine_policy().is_locked("diacritic_style") {
            return Err(DocError::BadValue);
        }
        self.update_config(|c| c.diacritic_style = style)
    }

    /// Đổi bảng mã xuất (Unicode dựng sẵn/tổ hợp, TCVN3, VNI Windows).
    pub fn set_output_charset(
        &self,
        charset: textvn_config::OutputCharset,
    ) -> Result<u64, DocError> {
        self.update_config(|c| c.output_charset = charset)
    }

    /// Bật/tắt tự động khôi phục từ tiếng Anh khi gõ sai.
    pub fn set_auto_restore_english(&self, enable: bool) -> Result<u64, DocError> {
        self.update_config(|c| c.auto_restore_english = enable)
    }

    /// Bật/tắt đặt dấu tự do (free marking).
    pub fn set_free_marking(&self, enable: bool) -> Result<u64, DocError> {
        self.update_config(|c| c.free_marking = enable)
    }

    /// Bật/tắt tự viết hoa chữ đầu câu.
    pub fn set_auto_capitalize(&self, enable: bool) -> Result<u64, DocError> {
        self.update_config(|c| c.auto_capitalize = enable)
    }

    /// Bật/tắt Quick Telex (`cc→ch`, `nn→ng`, …).
    pub fn set_quick_telex(&self, enable: bool) -> Result<u64, DocError> {
        self.update_config(|c| c.quick_telex = enable)
    }

    /// P6 (parity Windows/macOS/Linux): bật/tắt dự đoán văn bản
    /// (`suggest.enabled` — opt-in, mặc định TẮT).
    pub fn set_suggest_enabled(&self, enable: bool) -> Result<u64, DocError> {
        self.update_config(|c| c.suggest.enabled = enable)
    }

    /// EMOJI-6a (P0-11): bật/tắt gợi ý emoji inline khi gõ `:` (`suggest.emoji_inline`, mặc định BẬT).
    pub fn set_suggest_emoji_inline(&self, enable: bool) -> Result<u64, DocError> {
        self.update_config(|c| c.suggest.emoji_inline = enable)
    }

    /// P11: bật/tắt Math & Science (`math.enabled` — opt-in, mặc định TẮT).
    /// Nguồn sự thật duy nhất: lưu config → broadcast ConfigReload để TSF/hook
    /// nạp lại; UI (checkbox + tray) đọc từ đây nên không bao giờ lệch.
    pub fn set_math_enabled(&self, enable: bool) -> Result<u64, DocError> {
        self.update_config(|c| c.math.enabled = enable)
    }

    /// P11: Math & Science đang bật hay không (đọc từ config — cùng nguồn với UI).
    pub fn is_math_enabled(&self) -> bool {
        self.config().math.enabled
    }

    /// P11/E62: đảo trạng thái Math & Science (`Ctrl+Shift+M`), trả `(enabled_mới, version)`.
    pub fn toggle_math_enabled(&self) -> Result<(bool, u64), DocError> {
        if textvn_config::policy::machine_policy().is_locked("math.enabled") {
            return Err(DocError::BadValue);
        }
        let mut next = false;
        let ver = self.update_config(|c| {
            c.math.enabled = !c.math.enabled;
            next = c.math.enabled;
        })?;
        Ok((next, ver))
    }

    /// P11/E62: xoay vòng định dạng đầu ra Math (`Ctrl+Alt+M`):
    /// `AutoByApp → Normal → Latex → UnicodeMath → Typst → AutoByApp`.
    pub fn cycle_math_output_mode(&self) -> Result<(MathOutputMode, u64), DocError> {
        if textvn_config::policy::machine_policy().is_locked("math.output_mode") {
            return Err(DocError::BadValue);
        }
        let mut next = MathOutputMode::AutoByApp;
        let ver = self.update_config(|c| {
            c.math.output_mode = match c.math.output_mode {
                MathOutputMode::AutoByApp => MathOutputMode::Normal,
                MathOutputMode::Normal => MathOutputMode::Latex,
                MathOutputMode::Latex => MathOutputMode::UnicodeMath,
                MathOutputMode::UnicodeMath => MathOutputMode::Typst,
                MathOutputMode::Typst => MathOutputMode::AutoByApp,
            };
            next = c.math.output_mode;
        })?;
        Ok((next, ver))
    }

    /// Cho phép gõ tắt cả khi đang tắt tiếng Việt.
    pub fn set_allow_macro_when_vi_off(&self, enable: bool) -> Result<u64, DocError> {
        self.update_config(|c| c.allow_macro_when_vi_off = enable)
    }

    /// Bật hội thoại cài đặt khi khởi động tray.
    pub fn set_show_dialog_on_startup(&self, enable: bool) -> Result<u64, DocError> {
        self.update_config(|c| c.show_dialog_on_startup = enable)
    }

    /// Đổi chế độ Trợ lý ngữ pháp (off | highlight | autocorrect) (P4-0 §7).
    pub fn set_assist_mode(&self, mode: AssistMode) -> Result<u64, DocError> {
        self.update_config(|c| {
            c.assist.mode = mode;
            // 0.2.75: một lựa chọn duy nhất — "Tự sửa lỗi an toàn" luôn mức an toàn. Giữ `auto_fix`
            // khớp chế độ cho bản cũ đọc cùng file (engine mới chỉ nhìn `mode`).
            c.assist.auto_fix = if mode == AssistMode::Autocorrect {
                AssistAutoFix::Safe
            } else {
                AssistAutoFix::Off
            };
        })
    }

    /// Nút "Mặc định" (U-10, E165): XOÁ mọi khoá tuỳ chọn khỏi `config.json` (không ghi giá trị mặc định sản phẩm ⇒
    /// "mặc định của công ty" `policy.defaults` còn áp được); giữ bảng gõ tắt, emoji, từ tiếng Anh, **dữ liệu tự
    /// học** và khoá lạ (UniKey cũng không xoá bảng gõ tắt khi bấm Mặc định) — riêng công tắc tự học trở lại mặc
    /// định (bật, chưa quyết định). MỘT nguồn với macOS (`ime_config_reset_keys`) và Linux (`ime_settings_reset_defaults`):
    /// [`textvn_config::SettingsDoc::reset_keys`]. Lỗi ghi ⇒ bộ nhớ và số phiên bản giữ nguyên (như `update_config`).
    pub fn reset_config_defaults(&self) -> Result<u64, DocError> {
        let mut cfg = self.config.write().unwrap_or_else(|e| e.into_inner());
        let path = self.config_dir.join("config.json");
        let doc = textvn_config::doc::reset_config_file(&path)?;
        self.write_config_mirror(&doc);
        *cfg = textvn_config::policy::effective_config(Some(&doc.to_json()))
            .map_err(|_| DocError::BadValue)?;
        let next_ver = self.config_version.fetch_add(1, Ordering::SeqCst) + 1;
        Ok(next_ver)
    }

    /// Bật/tắt tự học (P7) bằng nút Cài đặt — ghi `decided` để lựa chọn được tôn trọng.
    pub fn set_style_learning(&self, enable: bool) -> Result<u64, DocError> {
        self.update_config(|c| {
            c.style_profile.enabled = enable;
            c.style_profile.decided = true;
        })
    }

    /// Xoá dữ liệu đã học (từ, cặp sửa, tổng Dream RSI); giữ công tắt tự học.
    pub fn clear_learned_style(&self) -> Result<u64, DocError> {
        // E101: bỏ luôn số đo đang gom chưa ghi — nếu không, lần ghi kế tiếp đưa số cũ trở lại.
        *self.rsi_pending() = (textvn_config::RsiTotals::default(), None);
        self.update_config(|c| {
            c.style_profile.words.clear();
            c.style_profile.corrections.clear();
            c.style_profile.rejections.clear();
            c.style_profile.rsi = textvn_config::RsiTotals::default();
        })
    }

    /// Vá các trường engine biết lên file hiện có (giữ khoá lạ do người dùng thêm).
    /// AUDIT-110: ghi CHỈ các mục đổi từ `old` sang `new` (một nguồn `SettingsDoc::apply_changes`, cùng
    /// macOS) — ghi cả cấu hình làm mặc định của công ty mất tác dụng.
    fn persist_config(&self, old: &Config, new: &Config) -> Result<(), DocError> {
        let path = self.config_dir.join("config.json");
        let mut doc = SettingsDoc::load(&path, DocKind::Config);
        let to_v = |c: &Config| serde_json::to_value(c).unwrap_or(serde_json::Value::Null);
        doc.apply_changes(&to_v(old), &to_v(new));
        doc.save(&path)?;
        self.write_config_mirror(&doc);
        Ok(())
    }

    /// R2-26 + E171: bản sao sandbox ghi TRƯỚC khi caller broadcast ConfigReload — TIP trong
    /// sandbox không đọc được `policy.json` nên cần `display_json` (`defaults + locked`).
    fn write_config_mirror(&self, doc: &SettingsDoc) {
        let displayed = textvn_config::policy::display_json(
            &doc.to_json(),
            textvn_config::policy::machine_policy(),
        );
        if let Err(e) =
            crate::sandbox_mirror::write_mirror(&self.config_dir, Some(&displayed), None)
        {
            eprintln!(
                "TextVN: ghi bản sao sandbox (config) thất bại ({:?})",
                e.kind()
            );
        }
    }

    fn persist_state(&self, state: &StateData) -> Result<(), DocError> {
        // Người gọi giữ khoá ghi state và sẽ tăng version sau khi ghi xong ⇒ bản này là version kế.
        let ver = self.state_version.load(Ordering::SeqCst) + 1;
        self.persist_state_at(state, ver)
    }

    /// TG-02: ghi `state` (ứng với version `ver`) dưới khoá ghi riêng; bản cũ hơn bản đã ghi thì bỏ qua.
    /// Thứ tự khoá luôn là state → state_persist (đường `persist_latest_state` đã thả khoá state) ⇒ không deadlock.
    fn persist_state_at(&self, state: &StateData, ver: u64) -> Result<(), DocError> {
        let mut written = self.state_persist.lock().unwrap_or_else(|e| e.into_inner());
        if *written != 0 && ver < *written {
            return Ok(());
        }
        self.write_state_file(state)?;
        *written = (*written).max(ver);
        Ok(())
    }

    fn write_state_file(&self, state: &StateData) -> Result<(), DocError> {
        let path = self.config_dir.join("state.json");
        let json = serde_json::to_string_pretty(state).map_err(|_| DocError::Io)?;
        atomic_write_file(&path, json.as_bytes()).map_err(|_| DocError::Io)?;
        // R2-26: bản sao sandbox (chỉ công tắc + override theo tên app — không nội dung).
        if let Err(e) = crate::sandbox_mirror::write_mirror(&self.config_dir, None, Some(&json)) {
            eprintln!(
                "TextVN: ghi bản sao sandbox (state) thất bại ({:?})",
                e.kind()
            );
        }
        Ok(())
    }
}

/// Trả về đường dẫn `%APPDATA%\TextVN` mặc định (review R3 minor 9: bỏ nhánh
/// "legacy" dead-code — primary và legacy từng trùng nhau).
pub fn default_config_dir() -> PathBuf {
    match std::env::var_os("APPDATA") {
        Some(appdata) => PathBuf::from(appdata).join("TextVN"),
        None => PathBuf::from(".textvn"),
    }
}

/// Ghi file an toàn (file tạm cùng thư mục → fsync → rename) — dùng chung với Linux.
fn atomic_write_file(path: &Path, content: &[u8]) -> std::io::Result<()> {
    textvn_config::doc::atomic_write(path, content)
}

/// Luật gõ tiếng Việt của TIP cho một app: toàn cục AND override (thiếu = bật).
pub fn effective_enabled(global: bool, app_override: Option<bool>) -> bool {
    global && app_override.unwrap_or(true)
}

/// Hạt giống version theo phiên tray: mili-giây Unix (≥ 1) — luôn khác các version một
/// phiên trước đã phát (đếm từ hạt giống của phiên đó lên vài nghìn).
fn session_version_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(1)
        .max(1)
}

#[cfg(test)]
mod tests {
    /// Vòng 29 — migration kill-switch một-lần (audit F1):
    /// state.json cũ (≤0.2.37 hoặc 0.2.38–0.2.40 nâng từ bản cũ) có
    /// assist_enabled=false và THIẾU flag ⇒ bật lại đúng 1 lần; tắt tay sau
    /// đó (flag đã true) ⇒ giữ tắt.
    #[test]
    fn migration_kill_switch_bat_lai_dung_mot_lan() {
        let dir = std::env::temp_dir().join(format!(
            "textvn_migration_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let state_file = dir.join("state.json");
        // state.json cũ: false + không flag (serde default false).
        std::fs::write(
            &state_file,
            r#"{"global_enabled":true,"apps":{},"last_version":"0.2.40","assist_enabled":false}"#,
        )
        .unwrap();
        let svc = super::SvcManager::new(Some(dir.clone()));
        assert!(svc.is_assist_enabled(), "migration phải bật lại đúng 1 lần");
        // File đã ghi flag=true; tắt tay → khởi động lại giữ tắt.
        svc.set_assist_enabled(false);
        let svc2 = super::SvcManager::new(Some(dir.clone()));
        assert!(
            !svc2.is_assist_enabled(),
            "tắt tay sau migration giữ nguyên tắt"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// R2-28: menu khay phải hiển thị đúng cái TIP làm — 4 tổ hợp toàn cục × override.
    #[test]
    fn effective_enabled_matches_tip_rule() {
        assert!(super::effective_enabled(true, None));
        assert!(super::effective_enabled(true, Some(true)));
        assert!(!super::effective_enabled(true, Some(false)));
        assert!(!super::effective_enabled(false, None));
        assert!(!super::effective_enabled(false, Some(true)));
        assert!(!super::effective_enabled(false, Some(false)));
    }

    fn seed_upgrade_env(dir: &std::path::Path) {
        // config "phiên bản cũ": method Vni + từ điển user + gõ tắt user
        let cfg = r#"{"config_version":1,"method":"vni","diacritic_style":"old",
            "auto_restore_english":false,"english_words":["cowork","list"],
            "macros":[{"trigger":"vn","expand":"Việt Nam","when":"always"}]}"#;
        let _ = std::fs::write(dir.join("config.json"), cfg);
        // state "phiên bản cũ": tắt global + per-app override + nhãn phiên cũ
        let st = r#"{"global_enabled":false,"apps":{"notepad.exe":false},
            "last_version":"0.2.9-test"}"#;
        let _ = std::fs::write(dir.join("state.json"), st);
    }

    /// CR-20/R2-33: nâng cấp phiên bản GIỮ NGUYÊN mọi lựa chọn của người dùng (kiểu gõ,
    /// tuỳ chọn, từ điển EN, gõ tắt, bật/tắt toàn cục, override theo app) — chỉ đổi nhãn
    /// phiên bản. Bản 0.2.10–0.2.27 reset tuỳ chọn ở mỗi lần cập nhật.
    #[test]
    fn version_change_keeps_user_choices() {
        let dir = std::env::temp_dir().join(format!("textvn_mig_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        seed_upgrade_env(&dir);

        let svc = SvcManager::new(Some(dir.clone()));
        assert!(svc.version_migrated(), "đổi phiên bản phải được nhận ra");
        assert!(!svc.first_run(), "đã có state.json → không phải lần đầu");

        let cfg = svc.config();
        assert_eq!(cfg.method, Method::Vni, "kiểu gõ người dùng chọn phải GIỮ");
        assert!(!cfg.auto_restore_english, "tuỳ chọn người dùng phải GIỮ");
        assert_eq!(
            cfg.english_words,
            vec!["cowork".to_string(), "list".to_string()],
            "từ điển EN user thêm phải GIỮ"
        );
        assert_eq!(cfg.macros.len(), 1, "gõ tắt user thêm phải GIỮ");

        let st = svc.state.read().unwrap_or_else(|e| e.into_inner());
        assert!(!st.global_enabled, "bật/tắt toàn cục phải GIỮ");
        assert_eq!(
            st.apps.get("notepad.exe"),
            Some(&false),
            "override app phải GIỮ"
        );
        assert_eq!(st.last_version, env!("CARGO_PKG_VERSION"));
        drop(st);

        // state.json trên đĩa cũng có nhãn mới
        let on_disk = std::fs::read_to_string(dir.join("state.json")).unwrap();
        assert!(on_disk.contains(env!("CARGO_PKG_VERSION")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// R2-25: chưa có state.json = lần đầu tray chạy cho tài khoản này.
    #[test]
    fn first_run_detected_only_without_state_file() {
        let dir = std::env::temp_dir().join(format!("textvn_first_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(SvcManager::new(Some(dir.clone())).first_run());
        assert!(!SvcManager::new(Some(dir.clone())).first_run());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Cùng phiên bản → KHÔNG reset (tuỳ chọn người dùng giữ nguyên lần mở sau).
    #[test]
    fn same_version_does_not_migrate() {
        let dir = std::env::temp_dir().join(format!("textvn_mig2_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let svc = SvcManager::new(Some(dir.clone()));
        assert!(
            !svc.version_migrated(),
            "lần đầu (chưa có nhãn) không phải migration"
        );
        let _ = svc.set_method(Method::Vni);

        // Mở lại: method Vni phải còn — chứng tỏ không bị reset
        let svc2 = SvcManager::new(Some(dir.clone()));
        assert!(!svc2.version_migrated());
        assert_eq!(svc2.config().method, Method::Vni);
        let _ = std::fs::remove_dir_all(&dir);
    }
    use super::*;

    #[test]
    fn svc_manager_initializes_and_toggles_state() {
        let temp_dir = std::env::temp_dir().join(format!("textvn_test_{}", std::process::id()));
        let svc = SvcManager::new(Some(temp_dir.clone()));

        assert!(svc.is_global_enabled());
        // Version khởi đầu duy nhất theo phiên (R2-31) — chỉ kiểm tăng đúng 1 mỗi lần.
        let start = svc.state_version();
        let (new_val, ver1) = svc.toggle_global_enabled();
        assert!(!new_val);
        assert_eq!(ver1, start + 1);

        let ver2 = svc.set_app_enabled("chrome.exe", true);
        assert_eq!(ver2, start + 2);
        assert!(svc.is_app_enabled("chrome.exe"));
        assert!(!svc.is_app_enabled("notepad.exe")); // theo global_enabled = false

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn svc_manager_switches_method_and_increments_version() {
        let temp_dir =
            std::env::temp_dir().join(format!("textvn_test_method_{}", std::process::id()));
        let svc = SvcManager::new(Some(temp_dir.clone()));

        assert_eq!(svc.config().method, Method::Telex);
        let start = svc.config_version();
        let next_ver = svc.set_method(Method::Vni).unwrap();
        assert_eq!(next_ver, start + 1);
        assert_eq!(svc.config().method, Method::Vni);

        let _ = fs::remove_dir_all(&temp_dir);
    }

    /// AUDIT-110 (P/N): cài mới ⇒ `config.json` chỉ có `config_version` (không ghi đủ mặc định); đổi Kiểu gõ ⇒
    /// chỉ thêm `method` — các mục khác vẫn để trống cho mặc định của công ty (`policy.defaults`) áp được.
    #[test]
    fn audit110_khay_chi_ghi_muc_doi() {
        let dir = std::env::temp_dir().join(format!("textvn_test_a110_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let svc = SvcManager::new(Some(dir.clone()));
        let read = || -> serde_json::Value {
            serde_json::from_str(&fs::read_to_string(dir.join("config.json")).unwrap()).unwrap()
        };
        let v = read();
        assert_eq!(v["config_version"], 1);
        assert_eq!(
            v.as_object().unwrap().len(),
            1,
            "cài mới: chỉ config_version — {v}"
        );
        svc.set_method(Method::Vni).unwrap();
        let v = read();
        assert_eq!(v["method"], "vni");
        assert!(
            v.get("assist").is_none() && v.get("suggest").is_none(),
            "{v}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn persist_keeps_unknown_keys_and_reset_keeps_macros() {
        let dir = std::env::temp_dir().join(format!("textvn_test_keep_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("config.json"),
            r#"{"config_version":1,"hotkeys":{"toggle_vi_en":"Ctrl+Shift+Space"},
               "macros":[{"trigger":"vn","expand":"Việt Nam"}]}"#,
        )
        .unwrap();
        let svc = SvcManager::new(Some(dir.clone()));
        svc.set_quick_telex(true).unwrap();
        svc.set_method(Method::Vni).unwrap();
        let on_disk: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(dir.join("config.json")).unwrap()).unwrap();
        assert_eq!(on_disk["hotkeys"]["toggle_vi_en"], "Ctrl+Shift+Space");
        assert_eq!(on_disk["quick_telex"], true);
        assert_eq!(on_disk["macros"][0]["expand"], "Việt Nam");

        svc.reset_config_defaults().unwrap();
        let cfg = svc.config();
        assert_eq!(cfg.method, Method::Telex);
        assert!(!cfg.quick_telex);
        assert_eq!(cfg.macros.len(), 1, "Mặc định không được xoá bảng gõ tắt");
        let _ = fs::remove_dir_all(&dir);
    }

    /// U-10 (E165): nút Mặc định XOÁ khoá tuỳ chọn khỏi tệp (không ghi giá trị mặc định sản phẩm), để mặc định công ty
    /// áp lại; số phiên bản tăng 1; gõ tắt và khoá lạ được giữ; bấm lặp lại không đổi gì.
    #[test]
    fn u10_reset_removes_option_keys_so_company_defaults_apply() {
        let dir = std::env::temp_dir().join(format!("textvn_test_u10_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("config.json"),
            r#"{"config_version":1,"method":"vni","quick_telex":true,"suggest":{"enabled":false},
               "hotkeys":{"toggle_vi_en":"Ctrl+Shift+Space"},
               "macros":[{"trigger":"vn","expand":"Việt Nam"}]}"#,
        )
        .unwrap();
        let svc = SvcManager::new(Some(dir.clone()));
        let before = svc.config_version();
        let ver = svc.reset_config_defaults().unwrap();
        assert_eq!(ver, before + 1);
        let v: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(dir.join("config.json")).unwrap()).unwrap();
        for k in ["method", "quick_telex", "suggest"] {
            assert!(v.get(k).is_none(), "khoá {k} phải bị xoá: {v}");
        }
        assert_eq!(v["macros"][0]["trigger"], "vn");
        assert_eq!(v["hotkeys"]["toggle_vi_en"], "Ctrl+Shift+Space");
        // Mặc định công ty áp lại cho mọi mục vừa được xoá.
        let pol = textvn_config::policy::Policy::parse(
            r#"{"policy_version":1,"defaults":{"method":"simple_telex","suggest":{"enabled":true}}}"#,
        )
        .unwrap();
        let eff = textvn_config::policy::parse_config_with_policy(
            &fs::read_to_string(dir.join("config.json")).unwrap(),
            &pol,
        )
        .unwrap();
        assert_eq!(eff.method, Method::SimpleTelex);
        assert!(eff.suggest.enabled);
        // Bấm lặp lại: tệp giữ nguyên.
        let first = fs::read_to_string(dir.join("config.json")).unwrap();
        svc.reset_config_defaults().unwrap();
        assert_eq!(fs::read_to_string(dir.join("config.json")).unwrap(), first);
        let _ = fs::remove_dir_all(&dir);
    }

    /// U-10 âm: không ghi được (đường dẫn là tệp, không phải thư mục) ⇒ báo lỗi, bộ nhớ và phiên bản giữ nguyên.
    #[test]
    fn u10_reset_failure_keeps_memory_and_version() {
        let path =
            std::env::temp_dir().join(format!("textvn_test_u10_fail_{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        let _ = fs::remove_file(&path);
        fs::write(&path, "not a directory").unwrap();
        let svc = SvcManager::new(Some(path.clone()));
        let (cfg, ver) = (svc.config(), svc.config_version());
        assert!(svc.reset_config_defaults().is_err());
        assert_eq!(svc.config(), cfg);
        assert_eq!(svc.config_version(), ver);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn corrupt_config_is_backed_up_not_lost() {
        let dir = std::env::temp_dir().join(format!("textvn_test_corrupt_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("config.json"), "{ not json").unwrap();
        let svc = SvcManager::new(Some(dir.clone()));
        assert_eq!(svc.config(), Config::default());
        assert_eq!(
            fs::read_to_string(dir.join("config.json.bak")).unwrap(),
            "{ not json"
        );
        assert!(
            textvn_config::parse_config(&fs::read_to_string(dir.join("config.json")).unwrap())
                .is_ok()
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// E230: khay khởi động đúng lúc phần mềm khác giữ hai tệp ⇒ không tệp nào mất nội dung.
    #[cfg(windows)]
    #[test]
    fn e230_khay_khoi_dong_khi_tep_dang_bi_giu() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = std::env::temp_dir().join(format!("textvn_e230_svc_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let cfg = r#"{"config_version":1,"method":"vni"}"#;
        let st = r#"{"global_enabled":true,"apps":{"putty.exe":false},"last_version":"0.2.124","assist_enabled":true,"assist_default_on":true}"#;
        fs::write(dir.join("config.json"), cfg).unwrap();
        fs::write(dir.join("state.json"), st).unwrap();
        // Lần chạy trước đã có bản sao cho ứng dụng sandbox.
        drop(SvcManager::new(Some(dir.clone())));
        let copy = crate::sandbox_mirror::mirror_dir(&dir).join("config.json");
        let copied = fs::read_to_string(&copy).unwrap();
        assert!(copied.contains("vni"));
        let hold = |name: &str| {
            fs::OpenOptions::new()
                .read(true)
                .share_mode(4)
                .open(dir.join(name))
                .unwrap()
        };
        let (a, b) = (hold("config.json"), hold("state.json"));
        let svc = SvcManager::new(Some(dir.clone()));
        assert_eq!(svc.set_method(Method::Viqr), Err(DocError::Io));
        drop((a, b));
        assert_eq!(fs::read_to_string(dir.join("config.json")).unwrap(), cfg);
        assert_eq!(fs::read_to_string(&copy).unwrap(), copied);
        assert!(fs::read_to_string(dir.join("state.json.bak"))
            .unwrap()
            .contains("putty.exe"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn failed_config_save_keeps_memory_and_version_unchanged() {
        let path =
            std::env::temp_dir().join(format!("textvn_test_save_failure_{}", std::process::id()));
        let _ = fs::remove_file(&path);
        fs::write(&path, "not a directory").unwrap();
        let svc = SvcManager::new(Some(path.clone()));

        let before = svc.config();
        let version = svc.config_version();
        assert_eq!(svc.set_method(Method::Vni), Err(DocError::Io));
        assert_eq!(svc.config(), before);
        assert_eq!(svc.config_version(), version);

        let _ = fs::remove_file(&path);
    }

    /// TG-02 (P): đổi chế độ "live" có hiệu lực + tăng version ngay, ghi đĩa sau vẫn ra đúng bản mới nhất.
    #[test]
    fn tg02_doi_che_do_truoc_roi_ghi_dia_sau() {
        let dir = std::env::temp_dir().join(format!("textvn_tg02_p_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let svc = SvcManager::new(Some(dir.clone()));
        let before = svc.is_global_enabled();
        let v0 = svc.state_version();
        let (now, v1) = svc.toggle_global_enabled_live();
        assert_eq!(now, !before);
        assert_eq!(v1, v0 + 1);
        assert_eq!(svc.is_global_enabled(), !before);
        svc.persist_latest_state().expect("ghi đĩa");
        let reread = SvcManager::new(Some(dir.clone()));
        assert_eq!(reread.is_global_enabled(), !before);
        let _ = fs::remove_dir_all(&dir);
    }

    /// TG-02 (B): bản chụp cũ (version thấp hơn bản đã ghi) không đè bản mới hơn trên đĩa.
    #[test]
    fn tg02_ban_cu_khong_de_ban_moi() {
        let dir = std::env::temp_dir().join(format!("textvn_tg02_b_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let svc = SvcManager::new(Some(dir.clone()));
        let stale = svc.state.read().unwrap().clone();
        let stale_ver = svc.state_version();
        let (now, _) = svc.toggle_global_enabled_live();
        svc.persist_latest_state().expect("ghi bản mới");
        svc.persist_state_at(&stale, stale_ver)
            .expect("bỏ qua bản cũ");
        let reread = SvcManager::new(Some(dir.clone()));
        assert_eq!(reread.is_global_enabled(), now, "bản cũ đã đè bản mới");
        let _ = fs::remove_dir_all(&dir);
    }

    /// TG-02 (N): ghi đĩa lỗi không lật lại chế độ người dùng vừa thấy; version đã broadcast giữ nguyên.
    #[test]
    fn tg02_ghi_loi_khong_lat_lai_che_do() {
        let path = std::env::temp_dir().join(format!("textvn_tg02_n_{}", std::process::id()));
        let _ = fs::remove_file(&path);
        fs::write(&path, "not a directory").unwrap();
        let svc = SvcManager::new(Some(path.clone()));
        let before = svc.is_global_enabled();
        let (now, v1) = svc.toggle_global_enabled_live();
        assert!(svc.persist_latest_state().is_err());
        assert_eq!(now, !before);
        assert_eq!(svc.is_global_enabled(), !before);
        assert_eq!(svc.state_version(), v1);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn failed_state_save_keeps_memory_and_version_unchanged() {
        let path =
            std::env::temp_dir().join(format!("textvn_test_state_failure_{}", std::process::id()));
        let _ = fs::remove_file(&path);
        fs::write(&path, "not a directory").unwrap();
        let svc = SvcManager::new(Some(path.clone()));

        let enabled = svc.is_global_enabled();
        let app = svc.is_app_enabled("chrome.exe");
        let version = svc.state_version();

        assert_eq!(svc.toggle_global_enabled(), (enabled, version));
        assert_eq!(svc.set_global_enabled(!enabled), (enabled, version));
        assert_eq!(svc.set_app_enabled("chrome.exe", !app), version);
        assert_eq!(svc.is_global_enabled(), enabled);
        assert_eq!(svc.is_app_enabled("chrome.exe"), app);
        assert_eq!(svc.state_version(), version);

        let _ = fs::remove_file(&path);
    }
}
