// SPDX-License-Identifier: GPL-3.0-or-later
//! MATH-2 P/N/B regression suite:
//! - `parse_hotkey_combo` / `match_math_hotkey` / `cycle_math_output_mode`
//! - `Ctrl+Shift+M` (toggle Math), `Ctrl+Alt+M` (cycle output mode), custom `config.math.hotkeys[]`
//!   across Linux (`ComposePolicy::LINUX`), Windows (`ComposePolicy::TSF`), and macOS (`EngineHost::new_imk`)
//! - AltGr (`Ctrl+Alt+<char>` and `Ctrl+Alt+Shift+<char>` for `±`, `≤`, `≥`) across all 3 OS,
//!   including CapsLock ON, secure field rejection (G8), and fail-open when disabled or unmapped.

use std::borrow::Cow;
use textvn_core::keymap::{vk, MOD_ALT, MOD_CAPS, MOD_CTRL, MOD_META, MOD_SHIFT};
use textvn_core::EngineOptions;
use textvn_ipc::Message;
use textvn_math::config::{HotkeySpec, MathOutputMode};
use textvn_session::compose::ComposePolicy;
use textvn_session::imk::ImkStrategy;
use textvn_session::pipeline::{
    cycle_math_output_mode, match_math_hotkey, parse_hotkey_combo, EngineHost, MOD_INJECTED,
};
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

fn has_ipc(cmds: &Commands, want: &Message) -> bool {
    cmds.as_slice()
        .iter()
        .any(|c| matches!(c, SessionCommand::Ipc(m) if m == want))
}

#[test]
fn parse_hotkey_combo_pnb() {
    // Positive: default and custom combos (case-insensitive, aliases).
    assert_eq!(
        parse_hotkey_combo("Ctrl+Shift+M"),
        Some((0x4D, MOD_CTRL | MOD_SHIFT))
    );
    assert_eq!(
        parse_hotkey_combo("ctrl + alt + m"),
        Some((0x4D, MOD_CTRL | MOD_ALT))
    );
    assert_eq!(
        parse_hotkey_combo("Ctrl+Alt+Space"),
        Some((vk::SPACE, MOD_CTRL | MOD_ALT))
    );
    assert_eq!(
        parse_hotkey_combo("Ctrl+Alt+V"),
        Some((0x56, MOD_CTRL | MOD_ALT))
    );
    assert_eq!(
        parse_hotkey_combo("Option+Cmd+F8"),
        Some((0x77, MOD_ALT | MOD_META))
    );
    assert_eq!(
        parse_hotkey_combo("Control+Shift+0"),
        Some((0x30, MOD_CTRL | MOD_SHIFT))
    );

    // Negative / Boundary: bare key, empty, duplicate keys, out-of-range F-key, unknown token.
    assert_eq!(parse_hotkey_combo(""), None);
    assert_eq!(parse_hotkey_combo("M"), None);
    assert_eq!(parse_hotkey_combo("Ctrl+"), None);
    assert_eq!(parse_hotkey_combo("Ctrl+M+N"), None);
    assert_eq!(parse_hotkey_combo("Ctrl+F0"), None);
    assert_eq!(parse_hotkey_combo("Ctrl+F13"), None);
    assert_eq!(parse_hotkey_combo("Ctrl+UnknownKey"), None);
    assert_eq!(parse_hotkey_combo("Ctrl+Shift"), None);
}

#[test]
fn cycle_math_output_mode_matches_tray_order() {
    let mut m = MathOutputMode::AutoByApp;
    let expected = [
        MathOutputMode::Normal,
        MathOutputMode::Latex,
        MathOutputMode::UnicodeMath,
        MathOutputMode::Typst,
        MathOutputMode::AutoByApp,
    ];
    for want in expected {
        m = cycle_math_output_mode(m);
        assert_eq!(m, want);
    }
}

#[test]
fn ctrl_shift_m_toggles_math_across_all_three_os_even_when_vi_off() {
    let mut opts = EngineOptions::default();
    opts.math.enabled = false;
    opts.math.output_mode = MathOutputMode::Normal;

    for (name, mut host) in make_hosts(opts) {
        host.set_enabled(false); // Both VI and Math start OFF
        let mut out = Commands::new();

        // Ctrl+Shift+M turns Math ON immediately + emits IPC ToggleMath + EatKey
        host.key_down(0x4D, 0, MOD_CTRL | MOD_SHIFT, &mut out);
        assert_eq!(out.decision(), Some(true), "{name}: must eat Ctrl+Shift+M");
        assert!(
            has_ipc(&out, &Message::ToggleMath),
            "{name}: must emit ToggleMath IPC"
        );
        assert!(
            host.engine().options().math.enabled,
            "{name}: math.enabled must flip ON immediately"
        );

        // Verify Math now actually expands `` `a `` -> `α`
        out.clear();
        host.key_down(0xC0, '`' as u32, 0, &mut out);
        out.clear();
        host.key_down(0x41, 'a' as u32, 0, &mut out);
        assert_eq!(
            committed_text(&out),
            "α",
            "{name}: Math chord must work immediately after Ctrl+Shift+M"
        );

        // CapsLock ON: Ctrl+Shift+M still toggles Math OFF
        out.clear();
        host.key_down(0x4D, 0, MOD_CTRL | MOD_SHIFT | MOD_CAPS, &mut out);
        assert_eq!(
            out.decision(),
            Some(true),
            "{name}: CapsLock must not break Ctrl+Shift+M"
        );
        assert!(
            !host.engine().options().math.enabled,
            "{name}: math.enabled must flip OFF"
        );
    }
}

#[test]
fn ctrl_shift_m_commits_open_preedit_before_toggling() {
    let opts = EngineOptions::default();
    for (name, mut host) in make_hosts(opts) {
        host.set_enabled(true);
        let mut out = Commands::new();
        for ch in ['v', 'i', 'e', 'e', 't'] {
            out.clear();
            let vk_c = ch.to_ascii_uppercase() as u32;
            host.key_down(vk_c, ch as u32, 0, &mut out);
        }
        assert!(
            host.is_composing(),
            "{name}: should be composing before toggle"
        );

        out.clear();
        host.key_down(0x4D, 0, MOD_CTRL | MOD_SHIFT, &mut out);
        assert_eq!(out.decision(), Some(true), "{name}: must eat Ctrl+Shift+M");
        assert_eq!(
            committed_text(&out),
            "viêt",
            "{name}: open word must commit cleanly before toggle"
        );
        assert!(!host.is_composing(), "{name}: composition must close");
        assert!(has_ipc(&out, &Message::ToggleMath));
    }
}

#[test]
fn ctrl_alt_m_cycles_mode_and_changes_live_output_across_all_three_os() {
    let mut opts = EngineOptions::default();
    opts.math.enabled = true;
    opts.math.output_mode = MathOutputMode::Normal;

    for (name, mut host) in make_hosts(opts) {
        host.set_enabled(true);
        let mut out = Commands::new();

        // Normal -> Latex
        host.key_down(0x4D, 0, MOD_CTRL | MOD_ALT, &mut out);
        assert_eq!(out.decision(), Some(true), "{name}: must eat Ctrl+Alt+M");
        assert!(
            has_ipc(&out, &Message::CycleMathMode),
            "{name}: must emit CycleMathMode IPC"
        );
        assert_eq!(
            host.engine().options().math.output_mode,
            MathOutputMode::Latex,
            "{name}: Normal -> Latex"
        );

        // Verify `` `/ `` now emits LaTeX `\frac{}{}`
        out.clear();
        host.key_down(0xC0, '`' as u32, 0, &mut out);
        out.clear();
        host.key_down(0xBF, '/' as u32, 0, &mut out);
        assert_eq!(
            committed_text(&out),
            "\\frac{}{}",
            "{name}: Latex mode must emit \\frac{{}}{{}}"
        );

        // Cycle through UnicodeMath -> Typst -> AutoByApp -> Normal
        for want in [
            MathOutputMode::UnicodeMath,
            MathOutputMode::Typst,
            MathOutputMode::AutoByApp,
            MathOutputMode::Normal,
        ] {
            out.clear();
            host.key_down(0x4D, 0, MOD_CTRL | MOD_ALT | MOD_CAPS, &mut out);
            assert_eq!(out.decision(), Some(true), "{name}: cycle to {want:?}");
            assert_eq!(host.engine().options().math.output_mode, want);
        }
    }
}

#[test]
fn custom_math_hotkeys_remap_and_clear_respected() {
    let mut opts = EngineOptions::default();
    opts.math.enabled = false;
    opts.math.hotkeys = vec![HotkeySpec {
        combo: Cow::Borrowed("Ctrl+Alt+K"),
        action: Cow::Borrowed("toggle_sticky"),
    }];

    assert_eq!(
        match_math_hotkey(&opts.math.hotkeys, 0x4B, MOD_CTRL | MOD_ALT),
        Some("toggle_sticky")
    );
    assert_eq!(
        match_math_hotkey(&opts.math.hotkeys, 0x4D, MOD_CTRL | MOD_SHIFT),
        None
    );

    for (name, mut host) in make_hosts(opts) {
        let mut out = Commands::new();
        // Old default Ctrl+Shift+M must NOT trigger when remapped
        host.key_down(0x4D, 0, MOD_CTRL | MOD_SHIFT, &mut out);
        assert_eq!(
            out.decision(),
            Some(false),
            "{name}: remapped out Ctrl+Shift+M must forward"
        );
        assert!(!host.engine().options().math.enabled);

        // Custom Ctrl+Alt+K toggles Math ON
        out.clear();
        host.key_down(0x4B, 0, MOD_CTRL | MOD_ALT, &mut out);
        assert_eq!(
            out.decision(),
            Some(true),
            "{name}: custom Ctrl+Alt+K eaten"
        );
        assert!(host.engine().options().math.enabled);
        assert!(has_ipc(&out, &Message::ToggleMath));
    }
}

#[test]
fn secure_field_and_injected_keys_block_math_hotkeys_and_altgr() {
    let mut opts = EngineOptions::default();
    opts.math.enabled = true;
    opts.math.altgr_enabled = true;

    for (name, mut host) in make_hosts(opts) {
        // Secure field (G8)
        host.set_field(true, 0, 0, 0, "browser");
        let mut out = Commands::new();
        host.key_down(0x4D, 0, MOD_CTRL | MOD_SHIFT, &mut out);
        assert_eq!(out.decision(), Some(false), "{name}: secure blocks toggle");
        assert!(host.engine().options().math.enabled);

        out.clear();
        host.key_down(0x41, 'a' as u32, MOD_CTRL | MOD_ALT, &mut out);
        assert_eq!(out.decision(), Some(false), "{name}: secure blocks AltGr");
        assert_eq!(committed_text(&out), "");

        // Non-secure, but injected key
        host.set_field(false, 0, 0, 0, "editor");
        out.clear();
        host.key_down(0x4D, 0, MOD_CTRL | MOD_SHIFT | MOD_INJECTED, &mut out);
        assert_eq!(
            out.decision(),
            Some(false),
            "{name}: injected blocks toggle"
        );
        assert!(host.engine().options().math.enabled);
    }
}

#[test]
fn altgr_works_on_all_three_os_including_shift_symbols_and_capslock() {
    let mut opts = EngineOptions::default();
    opts.math.enabled = true;
    opts.math.altgr_enabled = true;

    for (name, mut host) in make_hosts(opts) {
        host.set_enabled(false); // Works even in EN mode when math.enabled = true
        let cases: &[(u32, char, u32, &str)] = &[
            (0x41, 'a', MOD_CTRL | MOD_ALT, "α"),
            (0x41, 'A', MOD_CTRL | MOD_ALT | MOD_CAPS, "α"),
            (0x50, 'p', MOD_CTRL | MOD_ALT, "π"),
            (0xBB, '=', MOD_CTRL | MOD_ALT, "≠"),
            (0xBB, '+', MOD_CTRL | MOD_ALT | MOD_SHIFT, "±"),
            (0xBC, '<', MOD_CTRL | MOD_ALT | MOD_SHIFT, "≤"),
            (0xBE, '>', MOD_CTRL | MOD_ALT | MOD_SHIFT, "≥"),
            (0x38, '8', MOD_CTRL | MOD_ALT, "∞"),
        ];
        let mut out = Commands::new();
        for &(vk_k, ch, mods, want) in cases {
            out.clear();
            host.key_down(vk_k, ch as u32, mods, &mut out);
            assert_eq!(
                out.decision(),
                Some(true),
                "{name}: AltGr {ch:?} must be eaten"
            );
            assert_eq!(committed_text(&out), want, "{name}: AltGr {ch:?} -> {want}");
        }

        // Unmapped AltGr key ('z') must fail-open (ForwardKey)
        out.clear();
        host.key_down(0x5A, 'z' as u32, MOD_CTRL | MOD_ALT, &mut out);
        assert_eq!(
            out.decision(),
            Some(false),
            "{name}: unmapped AltGr+z must forward"
        );
        assert_eq!(committed_text(&out), "");
    }

    // When altgr_enabled = false, AltGr+a must forward on all 3 OS
    let mut off = EngineOptions::default();
    off.math.enabled = true;
    off.math.altgr_enabled = false;
    for (name, mut host) in make_hosts(off) {
        let mut out = Commands::new();
        host.key_down(0x41, 'a' as u32, MOD_CTRL | MOD_ALT, &mut out);
        assert_eq!(
            out.decision(),
            Some(false),
            "{name}: AltGr disabled must forward"
        );
        assert_eq!(committed_text(&out), "");
    }
}
