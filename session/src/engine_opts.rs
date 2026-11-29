// SPDX-License-Identifier: GPL-3.0-or-later
//! Cấu hình người dùng (`config.v1.json`, crate `textvn-config`) → `EngineOptions` của engine core.
//!
//! MỘT nguồn (G22): session tự sở hữu engine (P0-6 §2) nên ánh xạ nằm ở đây; `ffi` (`ime_instance_new`,
//! `ime_reload_config`) dùng lại. Chuyển nguyên văn từ `ffi/src/lib.rs`.

use textvn_config::Config;
use textvn_core::EngineOptions;

/// Nhận `Config` theo giá trị (E70): khối `math` (Vec hotkey 8 `String`) được MOVE sang
/// `EngineOptions` thay vì clone — `parse_config`/`ime_instance_new` bỏ được một lượt cấp phát.
pub fn options_from_config(cfg: Config) -> EngineOptions {
    EngineOptions {
        method: match cfg.method {
            textvn_config::Method::Telex => textvn_core::Method::Telex,
            textvn_config::Method::Vni => textvn_core::Method::Vni,
            textvn_config::Method::Viqr => textvn_core::Method::Viqr,
            textvn_config::Method::SimpleTelex => textvn_core::Method::SimpleTelex,
        },
        diacritic_style: match cfg.diacritic_style {
            textvn_config::DiacriticStyle::New => textvn_core::DiacriticStyle::New,
            textvn_config::DiacriticStyle::Old => textvn_core::DiacriticStyle::Old,
        },
        free_marking: cfg.free_marking,
        enabled: cfg.enabled,
        auto_restore_english: cfg.auto_restore_english,
        auto_capitalize: cfg.auto_capitalize,
        macro_trigger: match cfg.macro_trigger {
            textvn_config::MacroTrigger::Tab => textvn_core::MacroTrigger::Tab,
            textvn_config::MacroTrigger::Space => textvn_core::MacroTrigger::Space,
        },
        allow_macro_when_vi_off: cfg.allow_macro_when_vi_off,
        // `config.macros[]` / `config.emoji[]` (P0-3 §1.1) — gõ tắt/emoji
        macros: cfg
            .macros
            .iter()
            .map(|m| textvn_core::MacroDef {
                trigger: m.trigger.clone(),
                expand: m.expand.clone(),
                when: match m.when {
                    textvn_config::MacroWhen::Always => textvn_core::MacroWhen::Always,
                    textvn_config::MacroWhen::ViOn => textvn_core::MacroWhen::ViOn,
                },
            })
            .collect(),
        emoji: cfg
            .emoji
            .iter()
            .map(|e| textvn_core::Emoji {
                trigger: e.trigger.clone(),
                glyph: e.glyph.clone(),
            })
            .collect(),
        // `config.english_words[]` — danh sách từ EN giữ nguyên (opt-in, xem core/post/restore_en.rs)
        english_words: cfg.english_words.clone(),
        // P11 — Math Engine: reuse nguyên khối `math` của config (serde default
        // đủ; MathConfig: Clone + PartialEq cho set_options so-sánh).
        math: cfg.math,
        // P7 (vòng 54): User Style Profile — từ cá nhân (boost) + cặp sai→đúng
        // (suggestion-only). Rỗng khi `style_profile.enabled == false`.
        style_words: if cfg.style_profile.effective_enabled() {
            cfg.style_profile
                .words
                .iter()
                .map(|w| (w.word.clone(), w.count))
                .collect()
        } else {
            Vec::new()
        },
        style_corrections: if cfg.style_profile.effective_enabled() {
            cfg.style_profile
                .corrections
                .iter()
                .map(|c| (c.from.clone(), c.to.clone()))
                .collect()
        } else {
            Vec::new()
        },
        // RSI-5 Part 2: bảng phạt từ chối đã lưu (chỉ khi bật tự học — G8).
        style_rejections: if cfg.style_profile.effective_enabled() {
            cfg.style_profile
                .rejections
                .iter()
                .map(|r| (r.context.clone(), r.candidate.clone(), r.penalty))
                .collect()
        } else {
            Vec::new()
        },
        // P7: master-switch HỌC — chỉ bật khi style_profile.enabled (G8).
        style_learning_enabled: cfg.style_profile.effective_enabled(),
        quick_telex: cfg.quick_telex,
        suggest_vn_complete: cfg.suggest.enabled,
        suggest_space_complete: cfg.suggest.enabled
            && cfg.suggest.trigger == textvn_config::SuggestTrigger::TabAndSpace,
        output_charset: match cfg.output_charset {
            textvn_config::OutputCharset::UnicodePrecomposed => {
                textvn_core::OutputCharset::UnicodePrecomposed
            }
            textvn_config::OutputCharset::UnicodeDecomposed => {
                textvn_core::OutputCharset::UnicodeDecomposed
            }
            textvn_config::OutputCharset::Tcvn3 => textvn_core::OutputCharset::Tcvn3,
            textvn_config::OutputCharset::VniWindows => textvn_core::OutputCharset::VniWindows,
        },
    }
}
