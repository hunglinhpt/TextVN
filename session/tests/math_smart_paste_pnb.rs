// SPDX-License-Identifier: GPL-3.0-or-later
//! MATH-4 P/N/B regression suite:
//! - `Ctrl+Alt+V` hotkey triggers `SessionCommand::MathSmartPaste` + `EatKey` on Linux, TSF, IMK.
//! - `smart_paste_convert` selects Word/MathType (MathML + CF_HTML + Unicode), VS Code (LaTeX),
//!   Typst (Typst), and Chat/Slack (Unicode) under `AutoByApp`, and respects explicit `output_mode`.
//! - Hard rejects (URL, file path, currency, JSON, empty) return `None`.
//! - Secure field (G8) and disabled switches fail-open (`ForwardKey` / `None`).
//! - Dream RSI (G19) increments `accepts` and `chars_saved` without touching `keys_typed`.

use textvn_core::keymap::{MOD_ALT, MOD_CTRL};
use textvn_core::EngineOptions;
use textvn_math::config::MathOutputMode;
use textvn_session::compose::ComposePolicy;
use textvn_session::imk::ImkStrategy;
use textvn_session::pipeline::EngineHost;
use textvn_session::{Commands, SessionCommand};

fn make_hosts(opts: EngineOptions) -> Vec<(&'static str, EngineHost)> {
    vec![
        ("linux", EngineHost::new(ComposePolicy::LINUX, opts.clone())),
        ("tsf", EngineHost::new(ComposePolicy::TSF, opts.clone())),
        ("imk", EngineHost::new_imk(opts, ImkStrategy::Preedit)),
    ]
}

#[test]
fn ctrl_alt_v_emits_math_smart_paste_across_three_os() {
    let mut opts = EngineOptions::default();
    opts.math.enabled = true;
    opts.math.clipboard_smart_paste = true;

    for (name, mut host) in make_hosts(opts) {
        let mut out = Commands::new();
        host.key_down(0x56, 'v' as u32, MOD_CTRL | MOD_ALT, &mut out);
        assert_eq!(out.decision(), Some(true), "{name}: Ctrl+Alt+V eaten");
        assert!(
            out.as_slice()
                .iter()
                .any(|c| matches!(c, SessionCommand::MathSmartPaste)),
            "{name}: must emit MathSmartPaste"
        );
    }
}

#[test]
fn smart_paste_disabled_or_secure_fails_open() {
    // clipboard_smart_paste = false -> ForwardKey + convert returns None
    let mut opts = EngineOptions::default();
    opts.math.enabled = true;
    opts.math.clipboard_smart_paste = false;
    let mut host = EngineHost::new(ComposePolicy::TSF, opts);
    let mut out = Commands::new();
    host.key_down(0x56, 'v' as u32, MOD_CTRL | MOD_ALT, &mut out);
    assert_eq!(out.decision(), Some(false));
    assert!(host.smart_paste_convert("\\frac{a}{b}").is_none());

    // Secure field (G8) -> rejected even when enabled
    let mut opts_on = EngineOptions::default();
    opts_on.math.enabled = true;
    opts_on.math.clipboard_smart_paste = true;
    let mut host_sec = EngineHost::new(ComposePolicy::TSF, opts_on);
    host_sec.set_field(true, 0, 0, 0, "winword.exe");
    out.clear();
    host_sec.key_down(0x56, 'v' as u32, MOD_CTRL | MOD_ALT, &mut out);
    assert_eq!(out.decision(), Some(false));
    assert!(host_sec.smart_paste_convert("\\frac{a}{b}").is_none());
}

#[test]
fn smart_paste_convert_autobyapp_explicit_mode_hard_reject_and_dream_rsi() {
    let mut opts = EngineOptions::default();
    opts.math.enabled = true;
    opts.math.clipboard_smart_paste = true;
    opts.math.output_mode = MathOutputMode::AutoByApp;

    let mut host = EngineHost::new(ComposePolicy::TSF, opts.clone());

    // 1. Word -> MathML + CF_HTML + Unicode
    host.set_field(false, 0, 0, 0, "winword.exe");
    let rsi0 = host.engine().dream_rsi_snapshot();
    let word = host
        .smart_paste_convert("\\frac{a}{b}")
        .expect("Word MathML");
    assert_eq!(word.text, "a/b");
    assert!(word.mathml.as_deref().unwrap_or("").contains("<mfrac>"));
    assert!(word
        .html
        .as_deref()
        .unwrap_or("")
        .contains("StartFragment:"));

    // Dream RSI incremented cleanly (G19)
    let rsi1 = host.engine().dream_rsi_snapshot();
    assert_eq!(rsi1.accepts, rsi0.accepts + 1);
    assert!(rsi1.chars_saved >= rsi0.chars_saved + 3);
    assert_eq!(rsi1.keys_typed, rsi0.keys_typed);

    // 2. VS Code -> LaTeX
    host.set_field(false, 0, 0, 0, "code.exe");
    let code = host
        .smart_paste_convert("\\frac{a}{b}")
        .expect("VS Code LaTeX");
    assert_eq!(code.text, "\\frac{a}{b}");
    assert!(code.mathml.is_none());

    // 3. Typst -> Typst
    host.set_field(false, 0, 0, 0, "typst");
    let typ = host
        .smart_paste_convert("\\frac{a}{b}")
        .expect("Typst format");
    assert_eq!(typ.text, "frac(a, b)");
    assert!(typ.mathml.is_none());

    // 4. Slack -> Unicode
    host.set_field(false, 0, 0, 0, "slack.exe");
    let chat = host
        .smart_paste_convert("x^2 + y^2 = z^2")
        .expect("Chat Unicode");
    assert_eq!(chat.text, "x² + y² = z²");
    assert!(chat.mathml.is_none());

    // 5. Explicit Typst output_mode overrides AutoByApp even inside Word
    opts.math.output_mode = MathOutputMode::Typst;
    host.set_options(opts);
    host.set_field(false, 0, 0, 0, "winword.exe");
    let explicit_typ = host
        .smart_paste_convert("\\sqrt{x}")
        .expect("Explicit Typst override");
    assert_eq!(explicit_typ.text, "sqrt(x)");
    assert!(explicit_typ.mathml.is_none());

    // 6. Hard rejects (URL, Windows path, currency, JSON, empty) return None & don't bump RSI
    let rsi_before_reject = host.engine().dream_rsi_snapshot();
    for bad in [
        "",
        "https://example.com/a/b",
        "C:\\Users\\alice\\doc.tex",
        "$100.50",
        "{\"key\": 123}",
    ] {
        assert!(
            host.smart_paste_convert(bad).is_none(),
            "hard reject must return None for {bad:?}"
        );
    }
    assert_eq!(
        host.engine().dream_rsi_snapshot().accepts,
        rsi_before_reject.accepts
    );
}
