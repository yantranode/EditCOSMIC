// Copyright 2026 EditCOSMIC Contributors
// SPDX-License-Identifier: MPL-2.0

use std::ops::Range;
use std::path::Path;
use std::sync::{Arc, LazyLock};

use cosmic::iced::font::Font;
use cosmic::iced::core::text::highlighter::{self, Format};
use cosmic::iced::Color;
use regex::{Regex, RegexBuilder};
use two_face::re_exports::syntect::{highlighting, parsing};
use two_face::theme::EmbeddedLazyThemeSet;

use crate::settings::EditorTheme;

static SYNTAXES: LazyLock<parsing::SyntaxSet> =
    LazyLock::new(two_face::syntax::extra_no_newlines);

static THEMES: LazyLock<EmbeddedLazyThemeSet> = LazyLock::new(two_face::theme::extra);

const LINES_PER_SNAPSHOT: usize = 50;

/// Supported syntax highlighting modes for EditCOSMIC V1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SyntaxMode {
    #[default]
    PlainText,
    Markdown,
    Json,
    Toml,
    Yaml,
    Python,
    Rust,
    Bash,
    Html,
    Css,
    JavaScript,
}

impl SyntaxMode {
    pub const ALL: &'static [SyntaxMode] = &[
        SyntaxMode::PlainText,
        SyntaxMode::Markdown,
        SyntaxMode::Json,
        SyntaxMode::Toml,
        SyntaxMode::Yaml,
        SyntaxMode::Python,
        SyntaxMode::Rust,
        SyntaxMode::Bash,
        SyntaxMode::Html,
        SyntaxMode::Css,
        SyntaxMode::JavaScript,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            SyntaxMode::PlainText => "Plain Text",
            SyntaxMode::Markdown => "Markdown",
            SyntaxMode::Json => "JSON",
            SyntaxMode::Toml => "TOML",
            SyntaxMode::Yaml => "YAML",
            SyntaxMode::Python => "Python",
            SyntaxMode::Rust => "Rust",
            SyntaxMode::Bash => "Bash",
            SyntaxMode::Html => "HTML",
            SyntaxMode::Css => "CSS",
            SyntaxMode::JavaScript => "JavaScript",
        }
    }

    pub const fn token(self) -> &'static str {
        match self {
            SyntaxMode::PlainText => "txt",
            SyntaxMode::Markdown => "md",
            SyntaxMode::Json => "json",
            SyntaxMode::Toml => "toml",
            SyntaxMode::Yaml => "yaml",
            SyntaxMode::Python => "py",
            SyntaxMode::Rust => "rs",
            SyntaxMode::Bash => "sh",
            SyntaxMode::Html => "html",
            SyntaxMode::Css => "css",
            SyntaxMode::JavaScript => "js",
        }
    }

    /// Detect syntax mode from file path (extension / filename) and first-line shebang.
    pub fn detect(path: Option<&Path>, content: &str) -> Self {
        if let Some(p) = path {
            if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                let mode = match ext.to_ascii_lowercase().as_str() {
                    "md" | "markdown" | "mkd" | "mdx" => Some(SyntaxMode::Markdown),
                    "json" | "jsonc" | "json5" | "geojson" => Some(SyntaxMode::Json),
                    "toml" => Some(SyntaxMode::Toml),
                    "yaml" | "yml" => Some(SyntaxMode::Yaml),
                    "py" | "pyw" | "pyi" => Some(SyntaxMode::Python),
                    "rs" => Some(SyntaxMode::Rust),
                    "sh" | "bash" | "zsh" | "ksh" | "env" => Some(SyntaxMode::Bash),
                    "html" | "htm" | "xhtml" | "svg" | "xml" => Some(SyntaxMode::Html),
                    "css" | "scss" | "sass" | "less" => Some(SyntaxMode::Css),
                    "js" | "mjs" | "cjs" | "jsx" | "ts" | "mts" | "cts" | "tsx" => {
                        Some(SyntaxMode::JavaScript)
                    }
                    "txt" | "log" | "text" => Some(SyntaxMode::PlainText),
                    _ => None,
                };
                if let Some(m) = mode {
                    return m;
                }
            }

            if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                let mode = match name {
                    "Cargo.lock" => Some(SyntaxMode::Toml),
                    "package-lock.json" | "tsconfig.json" => Some(SyntaxMode::Json),
                    ".bashrc" | ".bash_profile" | ".bash_aliases" | ".zshrc" | ".zprofile"
                    | ".profile" | ".env" | "PKGBUILD" => Some(SyntaxMode::Bash),
                    "justfile" | "Justfile" => Some(SyntaxMode::Bash),
                    "README" | "LICENSE" => Some(SyntaxMode::PlainText),
                    _ => None,
                };
                if let Some(m) = mode {
                    return m;
                }
            }
        }

        // Fall back to shebang inspection on the first line.
        if let Some(first_line) = content.lines().next() {
            if let Some(rest) = first_line.strip_prefix("#!") {
                let lower = rest.to_ascii_lowercase();
                if lower.contains("python") {
                    return SyntaxMode::Python;
                }
                if lower.contains("bash") || lower.contains("/sh") || lower.contains("env sh") || lower.contains("zsh") {
                    return SyntaxMode::Bash;
                }
                if lower.contains("node") || lower.contains("deno") || lower.contains("bun") {
                    return SyntaxMode::JavaScript;
                }
            }
            let trimmed = first_line.trim_start();
            if trimmed.starts_with("<!DOCTYPE html") || trimmed.starts_with("<html") {
                return SyntaxMode::Html;
            }
        }

        SyntaxMode::PlainText
    }

    /// Returns whether this language treats `:` at line end as an indent trigger.
    pub const fn indents_after_colon(self) -> bool {
        matches!(self, SyntaxMode::Python | SyntaxMode::Yaml)
    }
}

impl std::fmt::Display for SyntaxMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

/// Highlight settings describing active search match overlays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHighlight {
    pub query: String,
    pub case_sensitive: bool,
    pub use_regex: bool,
    /// Optional active match range as `(line, start_byte, end_byte)` for single-line matches.
    pub active_line_range: Option<(usize, usize, usize)>,
}

/// Configuration passed into `EditHighlighter`.
#[derive(Debug, Clone, PartialEq)]
pub struct HighlightSettings {
    pub syntax: SyntaxMode,
    pub theme: EditorTheme,
    pub system_is_dark: bool,
    pub font_base: Font,
    pub font_bold: Font,
    pub search: Option<SearchHighlight>,
    /// Matching bracket pair coordinates as `(line, byte_col)`.
    pub brackets: Option<[(usize, usize); 2]>,
}

/// Per-span output from `EditHighlighter`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EditHighlight {
    pub color: Option<Color>,
    pub font: Option<Font>,
}

impl EditHighlight {
    pub fn to_format(&self) -> Format<Font> {
        Format {
            color: self.color,
            font: self.font,
        }
    }
}

fn syntax_theme(theme: EditorTheme, system_is_dark: bool) -> &'static highlighting::Theme {
    THEMES.get(theme.syntect_theme(system_is_dark))
}

fn to_iced_color(c: highlighting::Color) -> Color {
    Color::from_rgba8(c.r, c.g, c.b, c.a as f32 / 255.0)
}

fn compile_search_regex(spec: &SearchHighlight) -> Option<Regex> {
    if spec.query.is_empty() {
        return None;
    }
    let pattern = if spec.use_regex {
        spec.query.clone()
    } else {
        regex::escape(&spec.query)
    };
    RegexBuilder::new(&pattern)
        .case_insensitive(!spec.case_sensitive)
        .build()
        .ok()
}

/// Snapshot-cached syntect highlighter with live find-match and bracket-match overlays.
#[derive(Debug)]
pub struct EditHighlighter {
    syntax: &'static parsing::SyntaxReference,
    is_plain: bool,
    is_dark: bool,
    highlighter: highlighting::Highlighter<'static>,
    caches: Vec<(parsing::ParseState, parsing::ScopeStack)>,
    current_line: usize,
    font_base: Font,
    font_bold: Font,
    search_regex: Option<Arc<Regex>>,
    active_search: Option<(usize, usize, usize)>,
    brackets: Option<[(usize, usize); 2]>,
}

impl EditHighlighter {
    fn resolve_syntax(mode: SyntaxMode) -> (&'static parsing::SyntaxReference, bool) {
        if mode == SyntaxMode::PlainText {
            return (SYNTAXES.find_syntax_plain_text(), true);
        }
        let s = SYNTAXES
            .find_syntax_by_token(mode.token())
            .unwrap_or_else(|| SYNTAXES.find_syntax_plain_text());
        (s, false)
    }

    fn reset_cache(&mut self) {
        self.caches.clear();
        self.caches
            .push((parsing::ParseState::new(self.syntax), parsing::ScopeStack::new()));
        self.current_line = 0;
    }

    fn match_color(&self, active: bool) -> Color {
        if self.is_dark {
            if active {
                Color::from_rgb8(255, 168, 60) // vivid warm amber
            } else {
                Color::from_rgb8(245, 212, 92) // soft gold
            }
        } else if active {
            Color::from_rgb8(210, 72, 0) // deep burnt orange
        } else {
            Color::from_rgb8(176, 118, 0) // readable dark ochre
        }
    }

    fn bracket_color(&self) -> Color {
        if self.is_dark {
            Color::from_rgb8(100, 224, 240) // COSMIC cyan glow
        } else {
            Color::from_rgb8(0, 122, 148) // crisp teal
        }
    }

    fn overlay_span(
        spans: &mut Vec<(Range<usize>, EditHighlight)>,
        overlay_range: Range<usize>,
        overlay_hl: EditHighlight,
    ) {
        if overlay_range.start >= overlay_range.end {
            return;
        }
        let mut next = Vec::with_capacity(spans.len() + 2);
        let mut inserted = false;

        for (r, hl) in spans.drain(..) {
            if r.end <= overlay_range.start {
                next.push((r, hl));
            } else if r.start >= overlay_range.end {
                if !inserted {
                    next.push((overlay_range.clone(), overlay_hl));
                    inserted = true;
                }
                next.push((r, hl));
            } else {
                if r.start < overlay_range.start {
                    next.push((r.start..overlay_range.start, hl));
                }
                if !inserted {
                    next.push((overlay_range.clone(), overlay_hl));
                    inserted = true;
                }
                if r.end > overlay_range.end {
                    next.push((overlay_range.end..r.end, hl));
                }
            }
        }

        if !inserted {
            next.push((overlay_range, overlay_hl));
        }

        *spans = next;
    }
}

impl highlighter::Highlighter for EditHighlighter {
    type Settings = HighlightSettings;
    type Highlight = EditHighlight;
    type Iterator<'a> = std::vec::IntoIter<(Range<usize>, Self::Highlight)>;

    fn new(settings: &Self::Settings) -> Self {
        let (syntax, is_plain) = Self::resolve_syntax(settings.syntax);
        let is_dark = settings.theme.is_dark(settings.system_is_dark);
        let highlighter =
            highlighting::Highlighter::new(syntax_theme(settings.theme, settings.system_is_dark));
        let search_regex = settings
            .search
            .as_ref()
            .and_then(compile_search_regex)
            .map(Arc::new);
        let active_search = settings.search.as_ref().and_then(|s| s.active_line_range);

        Self {
            syntax,
            is_plain,
            is_dark,
            highlighter,
            caches: vec![(
                parsing::ParseState::new(syntax),
                parsing::ScopeStack::new(),
            )],
            current_line: 0,
            font_base: settings.font_base,
            font_bold: settings.font_bold,
            search_regex,
            active_search,
            brackets: settings.brackets,
        }
    }

    fn update(&mut self, new_settings: &Self::Settings) {
        let (syntax, is_plain) = Self::resolve_syntax(new_settings.syntax);
        self.syntax = syntax;
        self.is_plain = is_plain;
        self.is_dark = new_settings.theme.is_dark(new_settings.system_is_dark);
        self.highlighter = highlighting::Highlighter::new(syntax_theme(
            new_settings.theme,
            new_settings.system_is_dark,
        ));
        self.font_base = new_settings.font_base;
        self.font_bold = new_settings.font_bold;
        self.search_regex = new_settings
            .search
            .as_ref()
            .and_then(compile_search_regex)
            .map(Arc::new);
        self.active_search = new_settings
            .search
            .as_ref()
            .and_then(|s| s.active_line_range);
        self.brackets = new_settings.brackets;
        self.reset_cache();
    }

    fn change_line(&mut self, line: usize) {
        let snapshot = line / LINES_PER_SNAPSHOT;
        if snapshot < self.caches.len() {
            self.caches.truncate(snapshot + 1);
            self.current_line = snapshot * LINES_PER_SNAPSHOT;
        } else {
            self.caches.truncate(1);
            self.current_line = 0;
        }
    }

    fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
        let line_idx = self.current_line;
        self.current_line += 1;

        let mut spans: Vec<(Range<usize>, EditHighlight)> = Vec::new();

        if !self.is_plain {
            let (mut parser, mut scope_stack) = self
                .caches
                .last()
                .cloned()
                .unwrap_or_else(|| {
                    (
                        parsing::ParseState::new(self.syntax),
                        parsing::ScopeStack::new(),
                    )
                });

            // `extra_no_newlines` expects lines without trailing `\n`.
            let clean_line = line.strip_suffix('\n').unwrap_or(line);
            let clean_line = clean_line.strip_suffix('\r').unwrap_or(clean_line);

            if let Ok(ops) = parser.parse_line(clean_line, &SYNTAXES) {
                let mut byte_pos = 0usize;
                for (offset, op) in ops {
                    let end = offset.min(clean_line.len());
                    if end > byte_pos && clean_line.is_char_boundary(byte_pos) && clean_line.is_char_boundary(end) {
                        let style = self.highlighter.style_mod_for_stack(&scope_stack.scopes);
                        let color = style.foreground.map(to_iced_color);
                        let font = style.font_style.and_then(|fs| {
                            if fs.contains(highlighting::FontStyle::BOLD) {
                                Some(self.font_bold)
                            } else {
                                Some(self.font_base)
                            }
                        });
                        if color.is_some() || font.is_some() {
                            spans.push((byte_pos..end, EditHighlight { color, font }));
                        }
                    }
                    let _ = scope_stack.apply(&op);
                    byte_pos = end;
                }
                if byte_pos < clean_line.len() && clean_line.is_char_boundary(byte_pos) {
                    let style = self.highlighter.style_mod_for_stack(&scope_stack.scopes);
                    let color = style.foreground.map(to_iced_color);
                    let font = style.font_style.and_then(|fs| {
                        if fs.contains(highlighting::FontStyle::BOLD) {
                            Some(self.font_bold)
                        } else {
                            Some(self.font_base)
                        }
                    });
                    if color.is_some() || font.is_some() {
                        spans.push((byte_pos..clean_line.len(), EditHighlight { color, font }));
                    }
                }
            }

            if (line_idx + 1) % LINES_PER_SNAPSHOT == 0 {
                self.caches.push((parser, scope_stack));
            } else if let Some(last) = self.caches.last_mut() {
                *last = (parser, scope_stack);
            }
        }

        // Overlay search matches (skipping empty zero-width matches).
        if let Some(re) = self.search_regex.as_ref() {
            let max_len = line.len();
            let inactive_hl = EditHighlight {
                color: Some(self.match_color(false)),
                font: Some(self.font_bold),
            };
            let active_hl = EditHighlight {
                color: Some(self.match_color(true)),
                font: Some(self.font_bold),
            };
            for m in re.find_iter(line) {
                if m.start() < m.end() && m.end() <= max_len {
                    let is_active = self
                        .active_search
                        .is_some_and(|(l, s, e)| l == line_idx && s == m.start() && e == m.end());
                    Self::overlay_span(
                        &mut spans,
                        m.start()..m.end(),
                        if is_active { active_hl } else { inactive_hl },
                    );
                }
            }
        }

        // Overlay matching bracket pair.
        if let Some(pair) = self.brackets {
            let b_hl = EditHighlight {
                color: Some(self.bracket_color()),
                font: Some(self.font_bold),
            };
            for &(b_line, b_col) in &pair {
                if b_line == line_idx && b_col < line.len() && line.is_char_boundary(b_col) {
                    if let Some(ch) = line[b_col..].chars().next() {
                        let end = b_col + ch.len_utf8();
                        Self::overlay_span(&mut spans, b_col..end, b_hl);
                    }
                }
            }
        }

        spans.into_iter()
    }

    fn current_line(&self) -> usize {
        self.current_line
    }
}

/// Find a matching bracket pair `()`, `[]`, `{}` adjacent to the cursor `(line, byte_col)`.
pub fn find_matching_bracket(
    lines: &[&str],
    cursor_line: usize,
    cursor_col: usize,
) -> Option<[(usize, usize); 2]> {
    if cursor_line >= lines.len() {
        return None;
    }

    // Prefer bracket right before cursor, then bracket right after cursor.
    let line = lines[cursor_line];
    let mut candidates: [(usize, char); 2] = [(0, '\0'), (0, '\0')];
    let mut count = 0usize;

    if cursor_col > 0 && cursor_col <= line.len() && line.is_char_boundary(cursor_col) {
        if let Some((idx, ch)) = line[..cursor_col].char_indices().next_back() {
            if is_bracket(ch) {
                candidates[count] = (idx, ch);
                count += 1;
            }
        }
    }
    if cursor_col < line.len() && line.is_char_boundary(cursor_col) {
        if let Some(ch) = line[cursor_col..].chars().next() {
            if is_bracket(ch) {
                candidates[count] = (cursor_col, ch);
                count += 1;
            }
        }
    }

    for &(start_col, ch) in &candidates[..count] {
        let (target, forward) = match ch {
            '(' => (')', true),
            '[' => (']', true),
            '{' => ('}', true),
            ')' => ('(', false),
            ']' => ('[', false),
            '}' => ('{', false),
            _ => continue,
        };

        if let Some(other) = scan_bracket(lines, cursor_line, start_col, ch, target, forward) {
            return Some([(cursor_line, start_col), other]);
        }
    }

    None
}

fn is_bracket(ch: char) -> bool {
    matches!(ch, '(' | ')' | '[' | ']' | '{' | '}')
}

fn scan_bracket(
    lines: &[&str],
    start_line: usize,
    start_col: usize,
    open: char,
    close: char,
    forward: bool,
) -> Option<(usize, usize)> {
    const MAX_SCAN_LINES: usize = 2000;
    let mut depth = 0i32;

    if forward {
        let end_line = (start_line + MAX_SCAN_LINES).min(lines.len());
        for (l_idx, line) in lines.iter().enumerate().take(end_line).skip(start_line) {
            let start = if l_idx == start_line { start_col } else { 0 };
            for (rel_idx, ch) in line[start..].char_indices() {
                if ch == open {
                    depth += 1;
                } else if ch == close {
                    depth -= 1;
                    if depth == 0 {
                        return Some((l_idx, start + rel_idx));
                    }
                }
            }
        }
    } else {
        let min_line = start_line.saturating_sub(MAX_SCAN_LINES);
        for l_idx in (min_line..=start_line).rev() {
            let line = lines[l_idx];
            let end = if l_idx == start_line {
                let ch_len = line[start_col..].chars().next().map_or(0, char::len_utf8);
                start_col + ch_len
            } else {
                line.len()
            };
            for (idx, ch) in line[..end].char_indices().rev() {
                if ch == open {
                    depth += 1;
                } else if ch == close {
                    depth -= 1;
                    if depth == 0 {
                        return Some((l_idx, idx));
                    }
                }
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_common_languages() {
        assert_eq!(SyntaxMode::detect(Some(Path::new("main.rs")), ""), SyntaxMode::Rust);
        assert_eq!(SyntaxMode::detect(Some(Path::new("app.py")), ""), SyntaxMode::Python);
        assert_eq!(SyntaxMode::detect(Some(Path::new("Cargo.toml")), ""), SyntaxMode::Toml);
        assert_eq!(SyntaxMode::detect(Some(Path::new("config.yml")), ""), SyntaxMode::Yaml);
        assert_eq!(SyntaxMode::detect(Some(Path::new("data.json")), ""), SyntaxMode::Json);
        assert_eq!(SyntaxMode::detect(Some(Path::new("README.md")), ""), SyntaxMode::Markdown);
        assert_eq!(SyntaxMode::detect(Some(Path::new("index.html")), ""), SyntaxMode::Html);
        assert_eq!(SyntaxMode::detect(Some(Path::new("styles.css")), ""), SyntaxMode::Css);
        assert_eq!(SyntaxMode::detect(Some(Path::new("index.js")), ""), SyntaxMode::JavaScript);
        assert_eq!(SyntaxMode::detect(Some(Path::new("run.sh")), ""), SyntaxMode::Bash);
        assert_eq!(SyntaxMode::detect(None, "#!/usr/bin/env python3\nprint(1)"), SyntaxMode::Python);
        assert_eq!(SyntaxMode::detect(None, "#!/bin/bash\necho hi"), SyntaxMode::Bash);
        assert_eq!(SyntaxMode::detect(Some(Path::new("notes.txt")), ""), SyntaxMode::PlainText);
    }

    #[test]
    fn matches_nested_brackets() {
        let lines = vec!["fn main() {", "    let x = foo(bar(1));", "}"];
        assert_eq!(find_matching_bracket(&lines, 0, 11), Some([(0, 10), (2, 0)]));
        assert_eq!(find_matching_bracket(&lines, 1, 16), Some([(1, 15), (1, 22)]));
        assert_eq!(find_matching_bracket(&lines, 2, 1), Some([(2, 0), (0, 10)]));
    }
}
