// Copyright 2026 EditCOSMIC Contributors
// SPDX-License-Identifier: MPL-2.0

use std::path::PathBuf;

use cosmic::iced::Color;
use serde::{Deserialize, Serialize};
use two_face::theme::EmbeddedThemeName;

use crate::document::LineEnd;

/// Curated editor themes (12 options: System + 5 light + 6 dark).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum EditorTheme {
    #[default]
    System,
    PaperLight,
    Sepia,
    SolarizedLight,
    GruvboxLight,
    OneHalfLight,
    GraphiteDark,
    Nord,
    Dracula,
    GruvboxDark,
    SolarizedDark,
    Monokai,
}

impl EditorTheme {
    pub const ALL: &'static [EditorTheme] = &[
        EditorTheme::System,
        EditorTheme::PaperLight,
        EditorTheme::Sepia,
        EditorTheme::SolarizedLight,
        EditorTheme::GruvboxLight,
        EditorTheme::OneHalfLight,
        EditorTheme::GraphiteDark,
        EditorTheme::Nord,
        EditorTheme::Dracula,
        EditorTheme::GruvboxDark,
        EditorTheme::SolarizedDark,
        EditorTheme::Monokai,
    ];

    pub const fn index(self) -> u8 {
        match self {
            EditorTheme::System => 0,
            EditorTheme::PaperLight => 1,
            EditorTheme::Sepia => 2,
            EditorTheme::SolarizedLight => 3,
            EditorTheme::GruvboxLight => 4,
            EditorTheme::OneHalfLight => 5,
            EditorTheme::GraphiteDark => 6,
            EditorTheme::Nord => 7,
            EditorTheme::Dracula => 8,
            EditorTheme::GruvboxDark => 9,
            EditorTheme::SolarizedDark => 10,
            EditorTheme::Monokai => 11,
        }
    }

    pub const fn from_index(idx: u8) -> Self {
        match idx {
            1 => EditorTheme::PaperLight,
            2 => EditorTheme::Sepia,
            3 => EditorTheme::SolarizedLight,
            4 => EditorTheme::GruvboxLight,
            5 => EditorTheme::OneHalfLight,
            6 => EditorTheme::GraphiteDark,
            7 => EditorTheme::Nord,
            8 => EditorTheme::Dracula,
            9 => EditorTheme::GruvboxDark,
            10 => EditorTheme::SolarizedDark,
            11 => EditorTheme::Monokai,
            _ => EditorTheme::System,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            EditorTheme::System => "System",
            EditorTheme::PaperLight => "Paper",
            EditorTheme::Sepia => "Sepia",
            EditorTheme::SolarizedLight => "Solarized Light",
            EditorTheme::GruvboxLight => "Gruvbox Light",
            EditorTheme::OneHalfLight => "One Light",
            EditorTheme::GraphiteDark => "Graphite",
            EditorTheme::Nord => "Nord",
            EditorTheme::Dracula => "Dracula",
            EditorTheme::GruvboxDark => "Gruvbox Dark",
            EditorTheme::SolarizedDark => "Solarized Dark",
            EditorTheme::Monokai => "Monokai",
        }
    }

    pub const fn is_dark(self, system_is_dark: bool) -> bool {
        match self {
            EditorTheme::System => system_is_dark,
            EditorTheme::PaperLight
            | EditorTheme::Sepia
            | EditorTheme::SolarizedLight
            | EditorTheme::GruvboxLight
            | EditorTheme::OneHalfLight => false,
            EditorTheme::GraphiteDark
            | EditorTheme::Nord
            | EditorTheme::Dracula
            | EditorTheme::GruvboxDark
            | EditorTheme::SolarizedDark
            | EditorTheme::Monokai => true,
        }
    }

    pub const fn syntect_theme(self, system_is_dark: bool) -> EmbeddedThemeName {
        match self {
            EditorTheme::System => {
                if system_is_dark {
                    EmbeddedThemeName::Base16OceanDark
                } else {
                    EmbeddedThemeName::InspiredGithub
                }
            }
            EditorTheme::PaperLight => EmbeddedThemeName::InspiredGithub,
            EditorTheme::Sepia => EmbeddedThemeName::SolarizedLight,
            EditorTheme::SolarizedLight => EmbeddedThemeName::SolarizedLight,
            EditorTheme::GruvboxLight => EmbeddedThemeName::GruvboxLight,
            EditorTheme::OneHalfLight => EmbeddedThemeName::OneHalfLight,
            EditorTheme::GraphiteDark => EmbeddedThemeName::Base16OceanDark,
            EditorTheme::Nord => EmbeddedThemeName::Nord,
            EditorTheme::Dracula => EmbeddedThemeName::Dracula,
            EditorTheme::GruvboxDark => EmbeddedThemeName::GruvboxDark,
            EditorTheme::SolarizedDark => EmbeddedThemeName::SolarizedDark,
            EditorTheme::Monokai => EmbeddedThemeName::MonokaiExtended,
        }
    }

    /// Preview colors `(canvas, accent, keyword, string)` for the Settings theme swatch cards.
    pub fn swatch_colors(self, system_is_dark: bool) -> (Color, Color, Color, Color) {
        match self {
            EditorTheme::System => {
                if system_is_dark {
                    Self::GraphiteDark.swatch_colors(true)
                } else {
                    Self::PaperLight.swatch_colors(false)
                }
            }
            EditorTheme::PaperLight => (
                Color::from_rgb8(0xFC, 0xFC, 0xFD),
                Color::from_rgb8(0x00, 0x7A, 0xA8),
                Color::from_rgb8(0xA6, 0x26, 0xA4),
                Color::from_rgb8(0x2E, 0x85, 0x55),
            ),
            EditorTheme::Sepia => (
                Color::from_rgb8(0xF5, 0xEE, 0xDC),
                Color::from_rgb8(0x9C, 0x5A, 0x25),
                Color::from_rgb8(0x7B, 0x4A, 0x1E),
                Color::from_rgb8(0x3F, 0x74, 0x50),
            ),
            EditorTheme::SolarizedLight => (
                Color::from_rgb8(0xFD, 0xF6, 0xE3),
                Color::from_rgb8(0x26, 0x8B, 0xD2),
                Color::from_rgb8(0x85, 0x99, 0x00),
                Color::from_rgb8(0x2A, 0xA1, 0x98),
            ),
            EditorTheme::GruvboxLight => (
                Color::from_rgb8(0xFB, 0xF1, 0xC7),
                Color::from_rgb8(0xAF, 0x3A, 0x03),
                Color::from_rgb8(0x9D, 0x00, 0x06),
                Color::from_rgb8(0x79, 0x74, 0x0E),
            ),
            EditorTheme::OneHalfLight => (
                Color::from_rgb8(0xFA, 0xFA, 0xFA),
                Color::from_rgb8(0x01, 0x84, 0xBC),
                Color::from_rgb8(0xA6, 0x26, 0xA4),
                Color::from_rgb8(0x50, 0xA1, 0x4F),
            ),
            EditorTheme::GraphiteDark => (
                Color::from_rgb8(0x1E, 0x22, 0x28),
                Color::from_rgb8(0x52, 0xB8, 0xD4),
                Color::from_rgb8(0xB4, 0x8E, 0xAD),
                Color::from_rgb8(0xA3, 0xBE, 0x8C),
            ),
            EditorTheme::Nord => (
                Color::from_rgb8(0x2E, 0x34, 0x40),
                Color::from_rgb8(0x88, 0xC0, 0xD0),
                Color::from_rgb8(0x81, 0xA1, 0xC1),
                Color::from_rgb8(0xA3, 0xBE, 0x8C),
            ),
            EditorTheme::Dracula => (
                Color::from_rgb8(0x28, 0x2A, 0x36),
                Color::from_rgb8(0xBD, 0x93, 0xF9),
                Color::from_rgb8(0xFF, 0x79, 0xC6),
                Color::from_rgb8(0xF1, 0xFA, 0x8C),
            ),
            EditorTheme::GruvboxDark => (
                Color::from_rgb8(0x28, 0x28, 0x28),
                Color::from_rgb8(0xFE, 0x80, 0x19),
                Color::from_rgb8(0xFB, 0x49, 0x34),
                Color::from_rgb8(0xB8, 0xBB, 0x26),
            ),
            EditorTheme::SolarizedDark => (
                Color::from_rgb8(0x00, 0x2B, 0x36),
                Color::from_rgb8(0x2A, 0xA1, 0x98),
                Color::from_rgb8(0x85, 0x99, 0x00),
                Color::from_rgb8(0xB5, 0x89, 0x00),
            ),
            EditorTheme::Monokai => (
                Color::from_rgb8(0x27, 0x28, 0x22),
                Color::from_rgb8(0xA6, 0xE2, 0x2E),
                Color::from_rgb8(0xF9, 0x26, 0x72),
                Color::from_rgb8(0xE6, 0xDB, 0x74),
            ),
        }
    }
}

/// Serializable default line ending preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DefaultLineEnding {
    #[default]
    Lf,
    CrLf,
}

impl DefaultLineEnding {
    pub const fn to_line_end(self) -> LineEnd {
        match self {
            DefaultLineEnding::Lf => LineEnd::Lf,
            DefaultLineEnding::CrLf => LineEnd::CrLf,
        }
    }
}

/// Settings sidebar categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsCategory {
    #[default]
    Appearance,
    Editing,
    Files,
}

/// User preferences persisted to `$XDG_CONFIG_HOME/editcosmic/settings.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    // Appearance
    pub theme: EditorTheme,
    pub font_size: f32,
    pub line_height_ratio: f32,
    pub show_line_numbers: bool,
    pub highlight_current_line: bool,
    pub show_status_bar: bool,

    // Editing
    pub word_wrap: bool,
    pub auto_indent: bool,
    pub bracket_matching: bool,
    pub auto_close_pairs: bool,
    pub use_spaces: bool,
    pub tab_width: u8,

    // Files
    pub default_line_ending: DefaultLineEnding,
    pub trim_trailing_whitespace: bool,
    pub ensure_final_newline: bool,
    pub confirm_unsaved_close: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: EditorTheme::System,
            font_size: 14.0,
            line_height_ratio: 1.52,
            show_line_numbers: true,
            highlight_current_line: true,
            show_status_bar: true,
            word_wrap: false,
            auto_indent: true,
            bracket_matching: true,
            auto_close_pairs: true,
            use_spaces: true,
            tab_width: 4,
            default_line_ending: DefaultLineEnding::Lf,
            trim_trailing_whitespace: false,
            ensure_final_newline: true,
            confirm_unsaved_close: true,
        }
    }
}

impl Settings {
    pub const MIN_FONT_SIZE: f32 = 9.0;
    pub const MAX_FONT_SIZE: f32 = 32.0;

    pub fn config_path() -> Option<PathBuf> {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
            let mut p = PathBuf::from(xdg);
            p.push("editcosmic/settings.json");
            return Some(p);
        }
        std::env::var_os("HOME").map(|h| {
            let mut p = PathBuf::from(h);
            p.push(".config/editcosmic/settings.json");
            p
        })
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        let Ok(raw) = std::fs::read_to_string(&path) else {
            return Self::default();
        };
        let mut s: Self = serde_json::from_str(&raw).unwrap_or_default();
        s.sanitize();
        s
    }

    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(&path, json);
        }
    }

    pub fn sanitize(&mut self) {
        self.font_size = self.font_size.clamp(Self::MIN_FONT_SIZE, Self::MAX_FONT_SIZE);
        if !(1.15..=2.4).contains(&self.line_height_ratio) {
            self.line_height_ratio = 1.52;
        }
        if !matches!(self.tab_width, 2 | 4 | 8) {
            self.tab_width = 4;
        }
    }

    pub fn indent_string(&self) -> String {
        if self.use_spaces {
            " ".repeat(self.tab_width as usize)
        } else {
            "\t".to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_json_roundtrip() {
        let s = Settings {
            theme: EditorTheme::Nord,
            font_size: 16.0,
            tab_width: 2,
            use_spaces: false,
            trim_trailing_whitespace: true,
            ..Settings::default()
        };
        let json = serde_json::to_string(&s).unwrap();
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(back, s);
    }

    #[test]
    fn partial_json_uses_defaults() {
        let back: Settings = serde_json::from_str(r#"{"theme":"Dracula"}"#).unwrap();
        assert_eq!(back.theme, EditorTheme::Dracula);
        assert_eq!(back.tab_width, 4);
        assert!(back.auto_indent);
    }

    #[test]
    fn theme_index_roundtrip() {
        for &t in EditorTheme::ALL {
            assert_eq!(EditorTheme::from_index(t.index()), t);
        }
    }
}
