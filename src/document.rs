// Copyright 2026 EditCOSMIC Contributors
// SPDX-License-Identifier: MPL-2.0

use std::path::PathBuf;

use cosmic::iced::widget::text_editor::{self, Action, Cursor, Edit, Position};

use crate::syntax::{find_matching_bracket, SyntaxMode};

const MAX_UNDO_ENTRIES: usize = 120;

/// Supported file line endings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineEnd {
    #[default]
    Lf,
    CrLf,
}

impl LineEnd {
    pub const fn label(self) -> &'static str {
        match self {
            LineEnd::Lf => "LF",
            LineEnd::CrLf => "CRLF",
        }
    }

    pub const fn toggle(self) -> Self {
        match self {
            LineEnd::Lf => LineEnd::CrLf,
            LineEnd::CrLf => LineEnd::Lf,
        }
    }

    pub fn detect(raw: &str) -> Self {
        let crlf = raw.matches("\r\n").count();
        let total_lf = raw.bytes().filter(|&b| b == b'\n').count();
        let lone_lf = total_lf.saturating_sub(crlf);
        if crlf > 0 && crlf >= lone_lf {
            LineEnd::CrLf
        } else {
            LineEnd::Lf
        }
    }

    pub fn normalize_to_lf(raw: &str) -> String {
        raw.replace("\r\n", "\n")
    }

    pub fn serialize(self, lf_text: &str) -> String {
        match self {
            LineEnd::Lf => lf_text.to_string(),
            LineEnd::CrLf => lf_text.replace('\n', "\r\n"),
        }
    }
}

/// Cached document statistics for the status bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DocStats {
    pub lines: usize,
    pub words: usize,
    pub chars: usize,
}

impl DocStats {
    pub fn compute(text: &str) -> Self {
        let chars = text.chars().count();
        let words = text.split_whitespace().count();
        let lines = text.bytes().filter(|&b| b == b'\n').count() + 1;
        Self { lines, words, chars }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditGroup {
    None,
    TypingWord,
    Deleting,
    Other,
}

#[derive(Debug, Clone)]
struct UndoEntry {
    text: String,
    cursor: (usize, usize),
}

/// Represents a single open tab/document in EditCOSMIC.
pub struct Document {
    pub id: u64,
    pub content: text_editor::Content<cosmic::Renderer>,
    pub path: Option<PathBuf>,
    pub title: String,
    pub line_ending: LineEnd,
    pub saved_line_ending: LineEnd,
    pub encoding: &'static str,
    pub syntax: SyntaxMode,
    pub saved_text: String,
    pub dirty: bool,
    pub stats: DocStats,
    pub bracket_pair: Option<[(usize, usize); 2]>,
    pub scroll_id: cosmic::iced::widget::Id,
    pub editor_id: cosmic::iced::widget::Id,
    pub last_scroll_y: f32,
    undo_stack: Vec<UndoEntry>,
    redo_stack: Vec<UndoEntry>,
    last_edit_group: EditGroup,
}

impl Document {
    pub fn new_untitled(id: u64, number: usize, default_line_ending: LineEnd) -> Self {
        let title = if number <= 1 {
            "Untitled".to_string()
        } else {
            format!("Untitled {number}")
        };
        let empty = String::new();
        Self {
            id,
            content: text_editor::Content::new(),
            path: None,
            title,
            line_ending: default_line_ending,
            saved_line_ending: default_line_ending,
            encoding: "UTF-8",
            syntax: SyntaxMode::PlainText,
            saved_text: empty.clone(),
            dirty: false,
            stats: DocStats::compute(&empty),
            bracket_pair: None,
            scroll_id: cosmic::iced::widget::Id::unique(),
            editor_id: cosmic::iced::widget::Id::unique(),
            last_scroll_y: 0.0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_edit_group: EditGroup::None,
        }
    }

    pub fn from_file(id: u64, path: PathBuf, raw_content: &str) -> Self {
        let line_ending = LineEnd::detect(raw_content);
        let normalized = LineEnd::normalize_to_lf(raw_content);
        let syntax = SyntaxMode::detect(Some(&path), &normalized);
        let title = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Untitled")
            .to_string();
        let stats = DocStats::compute(&normalized);

        let mut doc = Self {
            id,
            content: text_editor::Content::with_text(&normalized),
            path: Some(path),
            title,
            line_ending,
            saved_line_ending: line_ending,
            encoding: "UTF-8",
            syntax,
            saved_text: normalized,
            dirty: false,
            stats,
            bracket_pair: None,
            scroll_id: cosmic::iced::widget::Id::unique(),
            editor_id: cosmic::iced::widget::Id::unique(),
            last_scroll_y: 0.0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_edit_group: EditGroup::None,
        };
        doc.update_bracket_match();
        doc
    }

    pub fn tab_label(&self) -> String {
        if self.dirty {
            format!("• {}", self.title)
        } else {
            self.title.clone()
        }
    }

    pub fn raw_text(&self) -> String {
        self.content.text()
    }

    pub fn cursor_position(&self) -> Position {
        self.content.cursor().position
    }

    /// 1-based `(line, char_col)` for status bar display.
    pub fn display_cursor(&self) -> (usize, usize) {
        let pos = self.cursor_position();
        let char_col = self
            .content
            .line(pos.line)
            .map(|l| {
                let clamped = pos.column.min(l.text.len());
                let safe = floor_char_boundary(&l.text, clamped);
                l.text[..safe].chars().count()
            })
            .unwrap_or(0);
        (pos.line + 1, char_col + 1)
    }

    /// Number of selected characters, if any.
    pub fn selection_char_count(&self) -> usize {
        self.content
            .selection()
            .map(|s| s.chars().count())
            .unwrap_or(0)
    }

    pub fn line_count(&self) -> usize {
        self.content.line_count().max(1)
    }

    pub fn folder_display(&self) -> String {
        match self.path.as_ref().and_then(|p| p.parent()) {
            Some(dir) if !dir.as_os_str().is_empty() => dir.display().to_string(),
            _ => "Unsaved".to_string(),
        }
    }

    pub fn formatted_byte_size(&self) -> String {
        let bytes = self.content.text().len();
        if bytes < 1024 {
            format!("{bytes} B")
        } else if bytes < 1024 * 1024 {
            format!("{:.1} KB", bytes as f64 / 1024.0)
        } else {
            format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
        }
    }

    /// Apply an editor action with optional auto-indent, undo coalescing, dirty tracking, and bracket match update.
    /// Returns `true` if the buffer text changed.
    pub fn perform_action(
        &mut self,
        action: Action,
        auto_indent_enabled: bool,
        indent_unit: &str,
        bracket_matching: bool,
    ) -> bool {
        let is_edit = action.is_edit();
        if !is_edit {
            self.content.perform(action);
            self.last_edit_group = EditGroup::None;
            if bracket_matching {
                self.update_bracket_match();
            } else {
                self.bracket_pair = None;
            }
            return false;
        }

        // Snapshot before edit for undo coalescing.
        let edit_group = match &action {
            Action::Edit(Edit::Insert(c)) if !c.is_whitespace() => EditGroup::TypingWord,
            Action::Edit(Edit::Backspace) | Action::Edit(Edit::Delete) => EditGroup::Deleting,
            _ => EditGroup::Other,
        };

        let should_push_undo = match (self.last_edit_group, edit_group) {
            (EditGroup::TypingWord, EditGroup::TypingWord) => false,
            (EditGroup::Deleting, EditGroup::Deleting) => false,
            _ => true,
        };

        if should_push_undo {
            self.push_undo_snapshot();
        }
        self.last_edit_group = edit_group;
        self.redo_stack.clear();

        // Capture auto-indent string before pressing Enter.
        let auto_indent = if auto_indent_enabled && matches!(action, Action::Edit(Edit::Enter)) {
            Some(self.compute_enter_indent(indent_unit))
        } else {
            None
        };

        self.content.perform(action);

        if let Some(indent) = auto_indent {
            for ch in indent.chars() {
                self.content.perform(Action::Edit(Edit::Insert(ch)));
            }
        }

        self.refresh_after_edit(bracket_matching);
        true
    }

    fn compute_enter_indent(&self, indent_unit: &str) -> String {
        let pos = self.cursor_position();
        let Some(line) = self.content.line(pos.line) else {
            return String::new();
        };
        let safe_col = floor_char_boundary(&line.text, pos.column.min(line.text.len()));
        let before = &line.text[..safe_col];
        let mut indent: String = before
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .collect();

        let trimmed = before.trim_end();
        let extra = trimmed.ends_with('{')
            || trimmed.ends_with('(')
            || trimmed.ends_with('[')
            || (self.syntax.indents_after_colon() && trimmed.ends_with(':'));
        if extra {
            indent.push_str(indent_unit);
        }
        indent
    }

    /// Push the current buffer state onto the undo stack.
    pub fn push_undo_snapshot(&mut self) {
        let pos = self.cursor_position();
        let entry = UndoEntry {
            text: self.content.text(),
            cursor: (pos.line, pos.column),
        };
        if self
            .undo_stack
            .last()
            .is_some_and(|last| last.text == entry.text)
        {
            return;
        }
        self.undo_stack.push(entry);
        if self.undo_stack.len() > MAX_UNDO_ENTRIES {
            self.undo_stack.remove(0);
        }
    }

    /// Replace the full buffer text as a single undoable operation.
    pub fn replace_all_text_with(
        &mut self,
        new_text: String,
        select_bytes: Option<(usize, usize)>,
        bracket_matching: bool,
    ) {
        self.push_undo_snapshot();
        self.redo_stack.clear();
        self.last_edit_group = EditGroup::Other;
        self.content = text_editor::Content::with_text(&new_text);

        if let Some((start_b, end_b)) = select_bytes {
            let (sl, sc) = byte_to_line_col(&new_text, start_b);
            let (el, ec) = byte_to_line_col(&new_text, end_b);
            self.move_and_select(Position { line: sl, column: sc }, Some(Position { line: el, column: ec }));
        }

        self.refresh_after_edit(bracket_matching);
    }

    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        let pos = self.cursor_position();
        self.redo_stack.push(UndoEntry {
            text: self.content.text(),
            cursor: (pos.line, pos.column),
        });
        self.content = text_editor::Content::with_text(&prev.text);
        self.move_and_select(
            Position {
                line: prev.cursor.0,
                column: prev.cursor.1,
            },
            None,
        );
        self.last_edit_group = EditGroup::None;
        self.refresh_after_edit(true);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        let pos = self.cursor_position();
        self.undo_stack.push(UndoEntry {
            text: self.content.text(),
            cursor: (pos.line, pos.column),
        });
        self.content = text_editor::Content::with_text(&next.text);
        self.move_and_select(
            Position {
                line: next.cursor.0,
                column: next.cursor.1,
            },
            None,
        );
        self.last_edit_group = EditGroup::None;
        self.refresh_after_edit(true);
        true
    }

    pub fn move_and_select(&mut self, anchor_or_pos: Position, sel_end: Option<Position>) {
        let max_line = self.line_count().saturating_sub(1);
        let clamp_pos = |content: &text_editor::Content<cosmic::Renderer>, p: Position| -> Position {
            let line = p.line.min(max_line);
            let col = content
                .line(line)
                .map(|l| floor_char_boundary(&l.text, p.column.min(l.text.len())))
                .unwrap_or(0);
            Position { line, column: col }
        };

        self.content.perform(Action::ClearSelection);
        if let Some(end) = sel_end {
            let a = clamp_pos(&self.content, anchor_or_pos);
            let b = clamp_pos(&self.content, end);
            // Put selection anchor at `a` and active cursor at `b`.
            self.content.move_to(Cursor {
                position: b,
                selection: Some(a),
            });
        } else {
            let p = clamp_pos(&self.content, anchor_or_pos);
            self.content.move_to(Cursor {
                position: p,
                selection: None,
            });
        }
        self.update_bracket_match();
    }

    pub fn toggle_line_ending(&mut self) {
        self.line_ending = self.line_ending.toggle();
        self.recompute_dirty();
    }

    /// Insert an opening/closing pair (e.g. `(` & `)`) and place the cursor inside.
    pub fn insert_pair(&mut self, open: char, close: char, bracket_matching: bool) {
        self.push_undo_snapshot();
        self.redo_stack.clear();
        self.last_edit_group = EditGroup::Other;
        self.content.perform(Action::Edit(Edit::Insert(open)));
        self.content.perform(Action::Edit(Edit::Insert(close)));
        self.content.perform(Action::Move(text_editor::Motion::Left));
        self.refresh_after_edit(bracket_matching);
    }

    pub fn serialized_for_save_with(&self, trim_trailing: bool, ensure_final_newline: bool) -> (String, String) {
        let mut text = self.content.text();
        if text.ends_with('\n') && self.saved_text.is_empty() && text.len() == 1 {
            text.clear();
        }
        let processed = process_text_for_save(&text, trim_trailing, ensure_final_newline);
        let serialized = self.line_ending.serialize(&processed);
        (serialized, processed)
    }

    pub fn mark_saved(&mut self, path: PathBuf, saved_normalized: String) {
        self.title = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Untitled")
            .to_string();
        if self.syntax == SyntaxMode::PlainText {
            self.syntax = SyntaxMode::detect(Some(&path), &saved_normalized);
        }
        self.path = Some(path);
        self.saved_text = saved_normalized;
        self.saved_line_ending = self.line_ending;
        self.dirty = false;
    }

    pub fn refresh_after_edit(&mut self, bracket_matching: bool) {
        let current = self.content.text();
        self.stats = DocStats::compute(&current);
        self.recompute_dirty_with(&current);
        if bracket_matching {
            self.update_bracket_match();
        } else {
            self.bracket_pair = None;
        }
    }

    fn recompute_dirty(&mut self) {
        let current = self.content.text();
        self.recompute_dirty_with(&current);
    }

    fn recompute_dirty_with(&mut self, current: &str) {
        let text_same = current == self.saved_text
            || (current.len() == self.saved_text.len() + 1
                && current.ends_with('\n')
                && current.starts_with(&self.saved_text));
        self.dirty = !text_same || self.line_ending != self.saved_line_ending;
    }

    pub fn update_bracket_match(&mut self) {
        let pos = self.cursor_position();
        let owned: Vec<String> = self.content.lines().map(|l| l.text.into_owned()).collect();
        let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
        self.bracket_pair = find_matching_bracket(&refs, pos.line, pos.column);
    }
}

pub fn floor_char_boundary(s: &str, mut idx: usize) -> usize {
    idx = idx.min(s.len());
    while idx > 0 && !s.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

pub fn process_text_for_save(text: &str, trim_trailing: bool, ensure_final_newline: bool) -> String {
    let mut out = if trim_trailing {
        let trailing_nl = text.ends_with('\n');
        let trimmed: Vec<&str> = text
            .split('\n')
            .map(|line| line.trim_end_matches([' ', '\t']))
            .collect();
        if trailing_nl && trimmed.last() == Some(&"") {
            let joined = trimmed[..trimmed.len() - 1].join("\n");
            format!("{joined}\n")
        } else {
            trimmed.join("\n")
        }
    } else {
        text.to_string()
    };

    if ensure_final_newline && !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

pub fn byte_to_line_col(text: &str, byte_idx: usize) -> (usize, usize) {
    let clamped = floor_char_boundary(text, byte_idx);
    let prefix = &text[..clamped];
    let line = prefix.bytes().filter(|&b| b == b'\n').count();
    let col = prefix.rfind('\n').map_or(clamped, |p| clamped - p - 1);
    (line, col)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_ending_detect_and_serialize() {
        assert_eq!(LineEnd::detect("a\r\nb\r\n"), LineEnd::CrLf);
        assert_eq!(LineEnd::detect("a\nb\n"), LineEnd::Lf);
        assert_eq!(LineEnd::normalize_to_lf("a\r\nb"), "a\nb");
        assert_eq!(LineEnd::CrLf.serialize("a\nb"), "a\r\nb");
    }

    #[test]
    fn stats_compute() {
        let s = DocStats::compute("hello world\nrust");
        assert_eq!(s.lines, 2);
        assert_eq!(s.words, 3);
        assert_eq!(s.chars, 16);
    }

    #[test]
    fn save_processing_trims_and_adds_newline() {
        assert_eq!(
            process_text_for_save("hello   \nworld\t", true, true),
            "hello\nworld\n"
        );
        assert_eq!(
            process_text_for_save("a  \nb  \n", true, false),
            "a\nb\n"
        );
        assert_eq!(process_text_for_save("", true, true), "");
    }
}
