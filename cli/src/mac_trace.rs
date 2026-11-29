// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-SO pha 2d — vết macOS sinh bằng CHÍNH `textvn_session::Session` (chế độ IMK) từ đúng JSON phím
//! `--emit-keys` mà `TraceTests.swift` (SF-1e) đọc. Phản chiếu `MacTrace.run` từng bước:
//! - engine nhận config với `enabled = true` (`engineConfig`), ngữ cảnh ô + hint chiến lược do
//!   `ime_strategy_resolve` (appdb rỗng) quyết, chiến lược xuất = `effectiveStrategy(hint, non_preedit)`;
//! - phím xuống/lên và reset đi qua `Session::event`; vết = lệnh session (`RetractPreedit` ghi như
//!   `set_preedit ""` — cùng từ vựng 5 lệnh của 3 adapter).
//!
//! `cargo xtask trace-diff` so vết này byte-to-byte với `corpus/traces/mac` (vết vàng của Swift).

use serde_json::Value;
use textvn_session::imk::ImkStrategy;
use textvn_session::{Caps, ResetKind, Session, SessionCommand, SessionEvent};

/// Caps IMK mặc định (`TextVNInputController.imkCaps` = PREEDIT | FIELD_DETECT | SELECTION).
const IMK_CAPS: u32 =
    textvn_ffi::IME_CAP_PREEDIT | textvn_ffi::IME_CAP_FIELD_DETECT | textvn_ffi::IME_CAP_SELECTION;

/// Một dòng vết: (bước, lệnh, chữ, n).
pub type Line = (usize, &'static str, String, u32);

fn engine_options(config_json: &str) -> textvn_core::EngineOptions {
    // `engineConfig`: ép `enabled = true` (ViState quyết bật/tắt, không phải config).
    let fixed = match serde_json::from_str::<Value>(config_json) {
        Ok(Value::Object(mut m)) => {
            m.insert("enabled".into(), Value::Bool(true));
            Value::Object(m).to_string()
        }
        _ => config_json.to_owned(),
    };
    textvn_session::engine_opts::options_from_config(
        textvn_config::parse_config(&fixed).unwrap_or_default(),
    )
}

fn non_preedit(config_json: &str) -> bool {
    serde_json::from_str::<Value>(config_json)
        .ok()
        .and_then(|v| v.get("non_preedit").and_then(Value::as_bool))
        .unwrap_or(false)
}

/// `StrategyResolver.resolve` (appdb rỗng) — hint `-1` khi lỗi.
fn resolve_hint(app_id: &str, role: u32, caps: u32, enabled: bool, secure: bool) -> i64 {
    let app = std::ffi::CString::new(app_id).unwrap_or_default();
    let ctx = textvn_ffi::ime_context_v1 {
        abi_version: textvn_ffi::IME_ABI_VERSION,
        enabled: u32::from(enabled),
        secure: u32::from(secure),
        field_role: role,
        caps,
        app_id: app.as_ptr(),
        element_name: std::ptr::null(),
        hint: -1,
    };
    let mut out = 0i64;
    if textvn_ffi::ime_strategy_resolve(&ctx, std::ptr::null(), 0, &mut out) == textvn_ffi::IME_OK {
        out
    } else {
        -1
    }
}

/// `outputStrategy(hint, nonPreedit)`: hint lạ ⇒ BackspaceType; `non_preedit` đổi Preedit ⇒
/// BackspaceType.
fn output_strategy(hint: i64, non_preedit: bool) -> ImkStrategy {
    let s = match hint {
        0 => ImkStrategy::Preedit,
        2 => ImkStrategy::SelectionReplace,
        3 => ImkStrategy::ForwardAsCommit,
        4 => ImkStrategy::Passthrough,
        _ => ImkStrategy::BackspaceType,
    };
    if non_preedit && s == ImkStrategy::Preedit {
        ImkStrategy::BackspaceType
    } else {
        s
    }
}

fn u32_of(v: &Value, k: &str) -> u32 {
    v.get(k).and_then(Value::as_u64).map_or(0, |n| n as u32)
}

/// Chạy một ca `--emit-keys` qua session IMK, trả các dòng vết theo thứ tự.
pub fn run_emitted(json: &str) -> Result<Vec<Line>, String> {
    let c: Value = serde_json::from_str(json).map_err(|e| format!("emit-keys JSON hỏng: {e}"))?;
    let cfg = c.get("config_json").and_then(Value::as_str).unwrap_or("{}");
    let app = c.get("app").cloned().unwrap_or(Value::Null);
    let caps = match u32_of(&app, "caps") {
        0 => IMK_CAPS,
        n => n,
    };
    let bundle = app.get("bundle").and_then(Value::as_str).unwrap_or("");
    let app_id = if bundle.is_empty() {
        "com.apple.textedit"
    } else {
        bundle
    };
    let role = u32_of(&app, "field_role");
    let enabled = app.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    let secure = app.get("secure").and_then(Value::as_bool).unwrap_or(false);
    let hint = resolve_hint(app_id, role, caps, enabled, secure);
    let mut np = non_preedit(cfg);
    let mut session =
        Session::with_engine_imk(Caps::none(), engine_options(cfg), output_strategy(hint, np));
    if let Some(h) = session.host_mut() {
        h.set_field(secure, role, caps, hint, app_id);
    }
    session.set_vi_on(enabled);

    let mut lines: Vec<Line> = Vec::new();
    let mut now = 1u64;
    let events = c
        .get("events")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for ev in &events {
        let step = ev.get("step").and_then(Value::as_u64).unwrap_or(0) as usize;
        let kind = ev.get("kind").and_then(Value::as_str).unwrap_or("");
        now += 30;
        let cmds = match kind {
            "config" => {
                if let Some(j) = ev.get("config_json").and_then(Value::as_str) {
                    np = non_preedit(j);
                    let strategy = output_strategy(hint, np);
                    let opts = engine_options(j);
                    // Đổi chiến lược khi `non_preedit` đổi: dựng lại chế độ IMK, giữ engine.
                    if let Some(h) = session.host_mut() {
                        h.set_options(opts);
                        h.set_imk_strategy(strategy);
                    }
                }
                continue;
            }
            "reset" => session.event(SessionEvent::Reset {
                kind: ResetKind::Focus,
                now_ms: now,
            }),
            "key" => {
                let vk = u32_of(ev, "vk");
                let ch = u32_of(ev, "ch");
                let mods = u32_of(ev, "mods");
                let injected = ev.get("injected").and_then(Value::as_bool).unwrap_or(false);
                let mods = if injected {
                    mods | textvn_session::pipeline::MOD_INJECTED
                } else {
                    mods
                };
                if ev.get("down").and_then(Value::as_u64).unwrap_or(1) == 1 {
                    session.event(SessionEvent::KeyDown {
                        vk,
                        ch,
                        mods,
                        now_ms: now,
                    })
                } else {
                    session.event(SessionEvent::KeyUp {
                        vk,
                        mods,
                        now_ms: now,
                    })
                }
            }
            _ => continue,
        };
        for cmd in cmds.into_vec() {
            let line = match cmd {
                SessionCommand::SetPreedit { text, .. } => {
                    let n = text.chars().count() as u32;
                    (step, "set_preedit", text, n)
                }
                SessionCommand::RetractPreedit => (step, "set_preedit", String::new(), 0),
                SessionCommand::Commit { text } => (step, "commit", text, 0),
                SessionCommand::DeleteBefore { chars } => {
                    (step, "delete_before", String::new(), u32::from(chars))
                }
                SessionCommand::EatKey => (step, "eat_key", String::new(), 0),
                SessionCommand::ForwardKey => (step, "forward_key", String::new(), 0),
                _ => continue,
            };
            lines.push(line);
        }
    }
    Ok(lines)
}
