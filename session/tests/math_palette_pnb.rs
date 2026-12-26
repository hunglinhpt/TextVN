// SPDX-License-Identifier: GPL-3.0-or-later
//! MATH-3 P/N/B regression suite:
//! - `Ctrl+Alt+Space` opens Quick Math Symbol Palette across Linux, Windows TSF, macOS IMK, and
//!   Wayland (preedit-only fallback when `inline_emoji_supported == false`).
//! - Live search via `lexicon::palette_search`, Up/Down navigation, Enter/Tab/1-9/click accept,
//!   mode-aware output (`Normal` → Unicode, `Latex` → `\alpha`, `Typst` → `alpha`),
//!   Dream RSI (`accepts` + `chars_saved`, `keys_typed` untouched — G19),
//!   MRU ranking promotion via `ScoreContext`, Esc/Backspace/FocusOut retract without committing
//!   search text, secure field rejection (G8), and disabled fail-open.

use textvn_core::keymap::{vk, MOD_ALT, MOD_CTRL};
use textvn_core::EngineOptions;
use textvn_math::config::MathOutputMode;
use textvn_session::compose::ComposePolicy;
use textvn_session::imk::ImkStrategy;
use textvn_session::math_palette::is_math_inline_label;
use textvn_session::pipeline::EngineHost;
use textvn_session::{Commands, SessionCommand};

fn make_hosts(opts: EngineOptions) -> Vec<(&'static str, EngineHost)> {
    vec![
        ("linux", EngineHost::new(ComposePolicy::LINUX, opts.clone())),
        ("tsf", EngineHost::new(ComposePolicy::TSF, opts.clone())),
        ("imk", EngineHost::new_imk(opts, ImkStrategy::Preedit)),
    ]
}

fn committed_text(cmds: &Commands) -> String {
    cmds.as_slice()
        .iter()
        .filter_map(|c| match c {
            SessionCommand::Commit { text } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

fn last_preedit(cmds: &Commands) -> Option<String> {
    cmds.as_slice().iter().rev().find_map(|c| match c {
        SessionCommand::SetPreedit { text, .. } => Some(text.clone()),
        _ => None,
    })
}

fn has_inline_show(cmds: &Commands) -> bool {
    cmds.as_slice()
        .iter()
        .any(|c| matches!(c, SessionCommand::EmojiInlineShow { items, .. } if !items.is_empty()))
}

#[test]
fn palette_open_search_accept_and_dream_rsi_across_three_os() {
    let mut opts = EngineOptions::default();
    opts.math.enabled = true;
    opts.math.output_mode = MathOutputMode::Normal;

    for (name, mut host) in make_hosts(opts) {
        let mut out = Commands::new();
        let rsi_before = host.engine().dream_rsi_snapshot();

        // Ctrl+Alt+Space opens palette with default items + preedit "∑ "
        host.set_now_ms(1_000);
        host.key_down(vk::SPACE, ' ' as u32, MOD_CTRL | MOD_ALT, &mut out);
        assert_eq!(out.decision(), Some(true), "{name}: palette hotkey eaten");
        assert!(host.math_palette_open(), "{name}: palette active");
        assert!(has_inline_show(&out), "{name}: inline popup shown");
        assert_eq!(last_preedit(&out).as_deref(), Some("∑ "), "{name}");

        // Type "int" to filter live
        for ch in ['i', 'n', 't'] {
            out.clear();
            host.set_now_ms(1_050);
            host.key_down(ch.to_ascii_uppercase() as u32, ch as u32, 0, &mut out);
            assert_eq!(out.decision(), Some(true), "{name}: query char eaten");
        }
        assert_eq!(last_preedit(&out).as_deref(), Some("∑ int"), "{name}");
        assert!(has_inline_show(&out), "{name}: filtered results shown");

        // Verify labels use LaTeX `\...` so adapters skip `:...:` colons
        let shown_items = out.as_slice().iter().find_map(|c| match c {
            SessionCommand::EmojiInlineShow { items, .. } => Some(items.clone()),
            _ => None,
        });
        let items = shown_items.expect("inline items");
        assert!(
            items
                .iter()
                .any(|(g, lbl)| *g == "∫" && is_math_inline_label(lbl)),
            "{name}: integral must appear with \\-prefixed label: {items:?}"
        );

        // Press Enter to commit first match ("∫")
        out.clear();
        host.set_now_ms(1_100);
        host.key_down(vk::RETURN, 0, 0, &mut out);
        assert_eq!(out.decision(), Some(true), "{name}: Enter eaten");
        assert!(!host.math_palette_open(), "{name}: palette closed");
        assert_eq!(committed_text(&out), "∫", "{name}: commits integral");
        assert!(
            out.as_slice()
                .iter()
                .any(|c| matches!(c, SessionCommand::EmojiInlineHide)),
            "{name}: hides inline popup"
        );
        assert_eq!(
            last_preedit(&out).as_deref(),
            Some(""),
            "{name}: clears preedit"
        );

        // G19 Dream RSI: accepts +1, chars_saved >= +1, keys_typed unchanged
        let rsi_after = host.engine().dream_rsi_snapshot();
        assert_eq!(
            rsi_after.accepts,
            rsi_before.accepts + 1,
            "{name}: Dream RSI accepts must increment"
        );
        assert!(
            rsi_after.chars_saved > rsi_before.chars_saved,
            "{name}: Dream RSI chars_saved must grow"
        );
        assert_eq!(
            rsi_after.keys_typed, rsi_before.keys_typed,
            "{name}: G19b keys_typed must not be polluted by palette accept"
        );
    }
}

#[test]
fn palette_respects_output_mode_latex_and_typst_and_quick_pick_and_click() {
    // Latex mode + quick pick '1'
    let mut opts = EngineOptions::default();
    opts.math.enabled = true;
    opts.math.output_mode = MathOutputMode::Latex;
    let mut host = EngineHost::new(ComposePolicy::TSF, opts);
    let mut out = Commands::new();

    host.set_now_ms(2_000);
    host.key_down(vk::SPACE, ' ' as u32, MOD_CTRL | MOD_ALT, &mut out);
    assert!(host.math_palette_open());

    // Quick pick '1' on empty query -> first default trigger "alpha" -> `\alpha`
    out.clear();
    host.set_now_ms(2_010);
    host.key_down(0x31, '1' as u32, 0, &mut out);
    assert_eq!(committed_text(&out), "\\alpha");
    assert!(!host.math_palette_open());
    // Dream RSI saves 6 chars for `\alpha` with 0 query chars!
    assert_eq!(host.engine().dream_rsi_snapshot().chars_saved, 6);

    // Typst mode + Down arrow + Tab accept (second item = "pi" -> `pi`)
    let mut opts_t = EngineOptions::default();
    opts_t.math.enabled = true;
    opts_t.math.output_mode = MathOutputMode::Typst;
    let mut host_t = EngineHost::new(ComposePolicy::LINUX, opts_t);
    out.clear();
    host_t.set_now_ms(3_000);
    host_t.key_down(vk::SPACE, ' ' as u32, MOD_CTRL | MOD_ALT, &mut out);
    out.clear();
    host_t.key_down(vk::DOWN, 0, 0, &mut out);
    out.clear();
    host_t.key_down(vk::TAB, 0, 0, &mut out);
    assert_eq!(committed_text(&out), "pi");

    // Mouse click (emoji_accept_event) accepts chosen index
    out.clear();
    host_t.set_now_ms(3_100);
    host_t.key_down(vk::SPACE, ' ' as u32, MOD_CTRL | MOD_ALT, &mut out);
    out.clear();
    host_t.emoji_accept_event(0, 3_150, &mut out);
    assert!(!host_t.math_palette_open());
    // MRU promoted "pi" to index 0 on reopen!
    assert_eq!(committed_text(&out), "pi");
}

#[test]
fn palette_wayland_preedit_fallback_and_retract_on_escape_and_reset() {
    let mut opts = EngineOptions::default();
    opts.math.enabled = true;
    opts.math.output_mode = MathOutputMode::Normal;
    let mut host = EngineHost::new(ComposePolicy::LINUX, opts);
    host.set_inline_emoji_supported(false); // Wayland wlroots mode

    let mut out = Commands::new();
    host.set_now_ms(4_000);
    host.key_down(vk::SPACE, ' ' as u32, MOD_CTRL | MOD_ALT, &mut out);
    assert!(host.math_palette_open());
    assert!(!has_inline_show(&out), "wlroots must not emit popup");
    let pre = last_preedit(&out).expect("wlroots shows candidate in preedit");
    assert!(pre.contains("α") && pre.contains("alpha"), "got {pre:?}");

    // Down arrow cycles candidate in preedit to π
    out.clear();
    host.key_down(vk::DOWN, 0, 0, &mut out);
    let pre2 = last_preedit(&out).expect("cycled preedit");
    assert!(pre2.contains("π") && pre2.contains("pi"), "got {pre2:?}");

    // Escape retracts preedit without committing
    out.clear();
    host.key_down(vk::ESCAPE, 0, 0, &mut out);
    assert!(!host.math_palette_open());
    assert_eq!(committed_text(&out), "");
    assert!(out
        .as_slice()
        .iter()
        .any(|c| matches!(c, SessionCommand::RetractPreedit)));

    // Open again, type query, then FocusOut/reset must retract (never commit "∑ sum")
    out.clear();
    host.key_down(vk::SPACE, ' ' as u32, MOD_CTRL | MOD_ALT, &mut out);
    for ch in ['s', 'u', 'm'] {
        out.clear();
        host.key_down(ch.to_ascii_uppercase() as u32, ch as u32, 0, &mut out);
    }
    out.clear();
    host.reset(false, &mut out);
    assert!(!host.math_palette_open());
    assert_eq!(committed_text(&out), "");
    assert!(out
        .as_slice()
        .iter()
        .any(|c| matches!(c, SessionCommand::RetractPreedit)));
}

#[test]
fn palette_disabled_secure_and_chord_fail_open() {
    // Both math.enabled and palette_enabled OFF -> fail-open (ForwardKey)
    let opts_off = EngineOptions::default();
    let mut host_off = EngineHost::new(ComposePolicy::TSF, opts_off);
    let mut out = Commands::new();
    host_off.key_down(vk::SPACE, ' ' as u32, MOD_CTRL | MOD_ALT, &mut out);
    assert_eq!(out.decision(), Some(false));
    assert!(!host_off.math_palette_open());

    // Secure field (G8) -> rejected even when math.enabled = true
    let mut opts_on = EngineOptions::default();
    opts_on.math.enabled = true;
    let mut host_sec = EngineHost::new(ComposePolicy::TSF, opts_on.clone());
    host_sec.set_field(true, 0, 0, 0, "browser");
    out.clear();
    host_sec.key_down(vk::SPACE, ' ' as u32, MOD_CTRL | MOD_ALT, &mut out);
    assert_eq!(out.decision(), Some(false));
    assert!(!host_sec.math_palette_open());

    // Pressing Ctrl+C while palette is open closes palette and forwards Ctrl+C to app
    let mut host = EngineHost::new(ComposePolicy::TSF, opts_on);
    out.clear();
    host.key_down(vk::SPACE, ' ' as u32, MOD_CTRL | MOD_ALT, &mut out);
    assert!(host.math_palette_open());
    out.clear();
    host.key_down(0x43, 0, MOD_CTRL, &mut out);
    assert!(!host.math_palette_open());
    assert_eq!(out.decision(), Some(false), "Ctrl+C must forward to app");
}
