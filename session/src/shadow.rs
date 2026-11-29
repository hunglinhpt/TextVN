// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-10 (P0-6 §6 bước 4, G22): bộ so "shadow" MỘT nguồn cho 3 OS — session CÓ engine chạy song
//! song mã cũ của adapter (`TEXTVN_SESSION_SHADOW=1`, CI/dev) và so từng phím. Trước đây TSF viết
//! bằng Rust (`engine_shadow.rs`), Linux bằng C (`lc_engine_shadow`), macOS chưa có; nay TSF và macOS
//! (qua C ABI `ime_shadow_*`) dùng chung bản này.
//!
//! Session nhận đúng những phím adapter sẽ đưa cho nó khi thay mã cũ, trừ phím đã bị nhánh RIÊNG
//! của adapter tiêu thụ ([`Route`]). Mỗi phím so:
//! - quyết định ăn/forward (key-down);
//! - tổng ký tự đã xoá và chữ đã chốt trong phím (adapter móc [`EngineShadow::legacy_sent`] ở chỗ
//!   gửi lên app);
//! - chữ đang soạn (preedit/marked) sau phím;
//! - chế độ Việt/Anh sau phím.
//!
//! Mã cũ vẫn là thứ DUY NHẤT được áp. Lệch ⇒ trả mặt nạ trường ([`F_EATEN`]…) để adapter ghi TÊN
//! trường + số đếm (G8: không bao giờ chữ), rồi resync để một lệch không kéo theo cả chuỗi. Module
//! không I/O và không đọc đồng hồ: adapter đưa `now_ms` ([`EngineShadow::set_now_ms`]).

use crate::compose::ComposePolicy;
use crate::imk_host::output_strategy;
use crate::{Caps, ResetKind, Session, SessionCommand, SessionEvent};

/// Lệch quyết định ăn/forward (key-down).
pub const F_EATEN: u32 = 1;
/// Lệch tổng ký tự đã xoá trong phím.
pub const F_DELETE: u32 = 2;
/// Lệch chữ đã chốt trong phím.
pub const F_COMMIT: u32 = 4;
/// Lệch chữ đang soạn sau phím.
pub const F_PREEDIT: u32 = 8;
/// Lệch chế độ Việt/Anh sau phím.
pub const F_MODE: u32 = 16;
/// Lệch chữ mờ (SF-10 mục 2) — chỉ so ở phím mà CẢ session lẫn mã cũ cùng vẽ lại chữ mờ.
pub const F_GHOST: u32 = 32;
/// Lệch kết quả kiểm câu lúc dừng gõ (SF-11 2b-5) — danh sách (loại, span) mã cũ vs session.
pub const F_ASSIST: u32 = 64;

/// Giới hạn byte chữ mã cũ chốt trong một phím được giữ để so (vượt ⇒ coi như lệch `commit`).
pub const LEGACY_COMMIT_MAX: usize = 1024;

/// Tên các trường lệch, ngăn bởi dấu phẩy (G8: chỉ tên trường).
#[must_use]
pub fn field_names(mask: u32) -> String {
    let names = [
        (F_EATEN, "eaten"),
        (F_DELETE, "delete"),
        (F_COMMIT, "commit"),
        (F_PREEDIT, "preedit"),
        (F_MODE, "mode"),
        (F_GHOST, "ghost"),
        (F_ASSIST, "assist"),
    ];
    names
        .iter()
        .filter(|(bit, _)| mask & bit != 0)
        .map(|(_, n)| *n)
        .collect::<Vec<_>>()
        .join(",")
}

/// Chính sách compose của session bóng.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShadowPolicy {
    /// Windows TSF.
    Tsf,
    /// IBus/Fcitx5.
    Linux,
    /// macOS IMK (chiến lược xuất đặt qua [`EngineShadow::set_context`]).
    Imk,
}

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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Legacy<'a> {
    /// Mã cũ nuốt phím (chỉ so ở key-down).
    pub eaten: bool,
    /// Chữ đang soạn sau phím.
    pub preedit: &'a str,
    /// Tiếng Việt bật sau phím.
    pub vi_on_after: bool,
}

/// Ngữ cảnh ô đã gửi session (đổi ⇒ gửi lại).
#[derive(Debug, Clone, PartialEq, Eq)]
struct FieldCtx {
    secure: bool,
    role: u32,
    caps: u32,
    hint: i64,
    app_id: String,
    strategy_hint: i64,
    non_preedit: bool,
}

/// Bóng session có engine của một ngữ cảnh nhập (thread TSF, input context Linux, controller IMK).
pub struct EngineShadow {
    session: Session,
    policy: ShadowPolicy,
    now_ms: u64,
    /// Số phím đã so / lệch / resync.
    pub keys: u32,
    pub mismatches: u32,
    pub resyncs: u32,
    vi_on: Option<bool>,
    field: Option<FieldCtx>,
    preedit: String,
    route: Route,
    legacy_del: u32,
    legacy_commit: String,
    legacy_overflow: bool,
    /// Chữ mờ mã cũ vẽ lại trong phím hiện tại (sau luật chung, bỏ cổng Trợ lý); `None` = chưa vẽ.
    legacy_ghost: Option<String>,
    /// Key-up đã đưa — chỉ TSF chống trùng (TSF có thể gọi `handle_key_up` ở CẢ pha test lẫn pha
    /// thật); IBus/Fcitx5/IMK báo mỗi key-up đúng một lần.
    last_up: Option<u32>,
    /// Đang giữa `begin` và key_down/key_up (document đổi lúc này thuộc về phím).
    in_key: bool,
}

impl std::fmt::Debug for EngineShadow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // G8: không in chữ.
        f.debug_struct("EngineShadow")
            .field("policy", &self.policy)
            .field("keys", &self.keys)
            .field("mismatches", &self.mismatches)
            .field("resyncs", &self.resyncs)
            .finish_non_exhaustive()
    }
}

/// Tuỳ chọn engine từ config JSON (`None`/hỏng ⇒ mặc định) — cùng đường engine cũ đọc config.
#[must_use]
pub fn engine_options(config_json: Option<&str>) -> textvn_core::EngineOptions {
    crate::engine_opts::options_from_config(
        config_json
            .and_then(|j| textvn_config::parse_config(j).ok())
            .unwrap_or_default(),
    )
}

impl EngineShadow {
    /// Session bóng với `policy` và config engine cũ đang dùng (`None` = mặc định).
    #[must_use]
    pub fn new(policy: ShadowPolicy, config_json: Option<&str>) -> Self {
        let opts = engine_options(config_json);
        let session = match policy {
            ShadowPolicy::Tsf => Session::with_engine(Caps::none(), ComposePolicy::TSF, opts),
            ShadowPolicy::Linux => Session::with_engine(Caps::none(), ComposePolicy::LINUX, opts),
            ShadowPolicy::Imk => {
                Session::with_engine_imk(Caps::none(), opts, output_strategy(-1, false))
            }
        };
        Self {
            session,
            policy,
            now_ms: 0,
            keys: 0,
            mismatches: 0,
            resyncs: 0,
            vi_on: None,
            field: None,
            preedit: String::new(),
            route: Route::Feed,
            legacy_del: 0,
            legacy_commit: String::new(),
            legacy_overflow: false,
            legacy_ghost: None,
            last_up: None,
            in_key: false,
        }
    }

    /// Chính sách của bóng.
    #[must_use]
    pub fn policy(&self) -> ShadowPolicy {
        self.policy
    }

    /// Đồng hồ đơn điệu của adapter (ms) cho sự kiện kế tiếp.
    pub fn set_now_ms(&mut self, now: u64) {
        self.now_ms = now;
    }

    /// Config engine cũ vừa nạp lại (hỏng ⇒ giữ tuỳ chọn cũ, như engine cũ).
    pub fn reload_config(&mut self, config_json: &str) {
        if let (Ok(cfg), Some(h)) = (
            textvn_config::parse_config(config_json),
            self.session.host_mut(),
        ) {
            h.set_options(crate::engine_opts::options_from_config(cfg));
        }
    }

    /// Đầu phím: đồng bộ chế độ Việt/Anh (setter thô — mã cũ chốt từ ở cổng của chính phím này);
    /// xoá nhật ký mã cũ.
    pub fn begin(&mut self, vi_on: bool) {
        self.in_key = true;
        self.route = Route::Feed;
        self.legacy_del = 0;
        self.legacy_commit.clear();
        self.legacy_overflow = false;
        self.legacy_ghost = None;
        if self.vi_on != Some(vi_on) {
            self.session.set_vi_on(vi_on);
            self.vi_on = Some(vi_on);
        }
    }

    /// Ô secure/terminal mã cũ vừa đo (TSF/Linux: không có hint/app id).
    pub fn set_field(&mut self, secure: bool, terminal: bool) {
        let role = if terminal {
            textvn_strategy::IME_FIELD_TERMINAL
        } else {
            0
        };
        self.set_context(secure, role, 0, -1, "", -1, false);
    }

    /// Ngữ cảnh ô đầy đủ: `hint` = hint mã cũ đẩy cho engine (`ime_context_v1.hint`); macOS:
    /// `strategy_hint` = `ime_strategy_resolve`, `non_preedit` = config ⇒ chiến lược xuất IMK theo
    /// `effectiveStrategy(strategy_hint, non_preedit)` (TSF/Linux bỏ qua hai trường này).
    #[allow(clippy::too_many_arguments)]
    pub fn set_context(
        &mut self,
        secure: bool,
        role: u32,
        caps: u32,
        hint: i64,
        app_id: &str,
        strategy_hint: i64,
        non_preedit: bool,
    ) {
        let ctx = FieldCtx {
            secure,
            role,
            caps,
            hint,
            app_id: app_id.to_owned(),
            strategy_hint,
            non_preedit,
        };
        if self.field.as_ref() == Some(&ctx) {
            return;
        }
        let imk = self.policy == ShadowPolicy::Imk;
        if let Some(h) = self.session.host_mut() {
            h.set_field(secure, role, caps, hint, app_id);
            if imk {
                h.set_imk_strategy(output_strategy(strategy_hint, non_preedit));
            }
        }
        self.field = Some(ctx);
    }

    /// Nhánh của phím hiện tại (chỉ nâng mức).
    pub fn note(&mut self, route: Route) {
        if route > self.route {
            self.route = route;
        }
    }

    /// Mã cũ xoá `del` ký tự / chốt `text` trong phím hiện tại.
    /// Mã cũ vừa vẽ lại chữ mờ trong phím hiện tại: `peek` = `peek_completion` của engine cũ, `gates`
    /// = bit `ghost::gate` mã cũ đo. Luật chung `ghost_text` áp ở đây (MỘT nguồn); cổng
    /// `ASSIST_VISIBLE` bị bỏ vì Trợ lý chưa chạy trong session (SF-10 mục 2 còn lại) — so chữ mờ của
    /// engine + cổng ô/gợi ý, không so trạng thái bảng Trợ lý.
    pub fn legacy_ghost(&mut self, peek: Option<&str>, gates: u32) {
        let g = gates & !crate::ghost::gate::ASSIST_VISIBLE & !crate::ghost::gate::TEXT_AFTER_CARET;
        self.legacy_ghost = Some(crate::ghost::ghost_text(peek, g).unwrap_or_default());
    }

    pub fn legacy_sent(&mut self, del: u32, text: &str) {
        self.legacy_del = self.legacy_del.saturating_add(del);
        if self.legacy_commit.len() + text.len() <= LEGACY_COMMIT_MAX {
            self.legacy_commit.push_str(text);
        } else {
            self.legacy_overflow = true;
        }
    }

    /// Mã cũ đổi document NGOÀI phím (timer trợ lý, chuột chọn gợi ý) ⇒ resync ngay; trong phím thì
    /// [`Self::note`] đã lo.
    pub fn resync_if_idle(&mut self) {
        if !self.in_key {
            self.resync();
        }
    }

    /// Mã cũ đổi engine/document ⇒ chốt + reset trong session.
    pub fn resync(&mut self) {
        self.resyncs = self.resyncs.saturating_add(1);
        let cmds = self.session.event(SessionEvent::Reset {
            kind: ResetKind::Focus,
            now_ms: self.now_ms,
        });
        self.mirror(cmds.as_slice());
    }

    /// Bộ kiểm chính tả OS mà mã cũ đang dùng cho Trợ lý (`None` = từ điển dựng sẵn) — để hai phía kiểm
    /// cùng một từ điển.
    pub fn set_assist_dictionary(
        &mut self,
        dict: Option<std::sync::Arc<dyn textvn_assist::dict::Dictionary + Send + Sync>>,
    ) {
        if let Some(h) = self.session.host_mut() {
            h.set_assist_dictionary(dict);
        }
    }

    /// SF-11 (2b-5): timer dừng gõ của mã cũ vừa nhảy và mã cũ kiểm câu ra `legacy` (loại, đầu, cuối —
    /// ký tự Unicode). So với lần kiểm của session trên CÙNG câu engine đang giữ. `Some(mask)` = đã so (0 =
    /// khớp, [`F_ASSIST`] = lệch); `None` = session còn từ đang soạn (không so). Không đổi trạng thái gõ
    /// (không resync) — kiểm câu không sửa document.
    pub fn assist_idle(
        &mut self,
        legacy: &[(textvn_assist::IssueKind, usize, usize)],
    ) -> Option<u32> {
        let mut ours = self.session.host()?.idle_check_issues()?;
        let mut theirs = legacy.to_vec();
        let key = |t: &(textvn_assist::IssueKind, usize, usize)| (t.1, t.2, format!("{:?}", t.0));
        ours.sort_by_key(key);
        theirs.sort_by_key(key);
        if ours == theirs {
            return Some(0);
        }
        self.mismatches = self.mismatches.saturating_add(1);
        Some(F_ASSIST)
    }

    /// Mất focus / composition bị app kết thúc.
    pub fn focus_out(&mut self) {
        let cmds = self.session.event(SessionEvent::FocusOut);
        self.mirror(cmds.as_slice());
    }

    /// Toolkit chủ động reset (IBus `engine_reset`, Fcitx5 `reset`) — không phải resync.
    pub fn toolkit_reset(&mut self) {
        let cmds = self.session.event(SessionEvent::Reset {
            kind: ResetKind::Toolkit,
            now_ms: self.now_ms,
        });
        self.mirror(cmds.as_slice());
    }

    fn mirror(&mut self, cmds: &[SessionCommand]) -> Summary {
        let mut sum = Summary::default();
        for c in cmds {
            match c {
                SessionCommand::SetPreedit { text, .. } => self.preedit.clone_from(text),
                SessionCommand::RetractPreedit => self.preedit.clear(),
                SessionCommand::Commit { text } => {
                    self.preedit.clear();
                    if sum.commit.len() + text.len() <= LEGACY_COMMIT_MAX {
                        sum.commit.push_str(text);
                    } else {
                        sum.overflow = true;
                    }
                }
                SessionCommand::DeleteBefore { chars } => {
                    sum.del = sum.del.saturating_add(u32::from(*chars));
                }
                SessionCommand::EatKey => sum.eaten = Some(true),
                SessionCommand::ForwardKey => sum.eaten = Some(false),
                SessionCommand::ModeIndicator { vi_on } => self.vi_on = Some(*vi_on),
                SessionCommand::Ghost { text } => sum.ghost = Some(text.clone()),
                _ => {}
            }
        }
        sum
    }

    /// Key-down (`ch` = ký tự in được hoặc 0) + kết quả mã cũ. `Some(mask)` = đã so (0 = khớp);
    /// `None` = không so (nhánh riêng / resync).
    pub fn key_down(&mut self, vk: u32, ch: u32, mods: u32, legacy: &Legacy<'_>) -> Option<u32> {
        self.last_up = None;
        let now_ms = self.now_ms;
        self.finish_key(
            SessionEvent::KeyDown {
                vk,
                ch,
                mods,
                now_ms,
            },
            true,
            legacy,
        )
    }

    /// Key-up + kết quả mã cũ. Trùng key-up (pha test rồi pha thật) ⇒ bỏ.
    pub fn key_up(&mut self, vk: u32, mods: u32, legacy: &Legacy<'_>) -> Option<u32> {
        if self.policy == ShadowPolicy::Tsf && self.last_up == Some(vk) {
            self.in_key = false;
            return None;
        }
        self.last_up = Some(vk);
        let now_ms = self.now_ms;
        self.finish_key(SessionEvent::KeyUp { vk, mods, now_ms }, false, legacy)
    }

    fn finish_key(&mut self, ev: SessionEvent<'_>, down: bool, legacy: &Legacy<'_>) -> Option<u32> {
        self.in_key = false;
        match self.route {
            Route::Skip => return None,
            Route::Resync => {
                self.resync();
                return None;
            }
            Route::Feed | Route::FeedResync => {}
        }
        let cmds = self.session.event(ev);
        let sum = self.mirror(cmds.as_slice());
        if self.route == Route::FeedResync {
            self.resync();
            return None;
        }
        self.keys = self.keys.saturating_add(1);
        let mut mask = 0;
        if down && sum.eaten != Some(legacy.eaten) {
            mask |= F_EATEN;
        }
        if sum.del != self.legacy_del {
            mask |= F_DELETE;
        }
        if sum.overflow || self.legacy_overflow || sum.commit != self.legacy_commit {
            mask |= F_COMMIT;
        }
        if self.preedit != legacy.preedit {
            mask |= F_PREEDIT;
        }
        if let (Some(s), Some(l)) = (sum.ghost.as_ref(), self.legacy_ghost.as_ref()) {
            if s != l {
                mask |= F_GHOST;
            }
        }
        if self.vi_on != Some(legacy.vi_on_after) {
            mask |= F_MODE;
        }
        if mask != 0 {
            self.mismatches = self.mismatches.saturating_add(1);
            self.resync();
        }
        Some(mask)
    }
}

#[derive(Default)]
struct Summary {
    eaten: Option<bool>,
    del: u32,
    commit: String,
    overflow: bool,
    ghost: Option<String>,
}
