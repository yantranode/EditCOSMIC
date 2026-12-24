// Copyright 2026 EditCOSMIC Contributors
// SPDX-License-Identifier: MPL-2.0

use regex::{Regex, RegexBuilder};

use crate::syntax::SearchHighlight;

/// A single search match inside the normalized `\n` document text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchSpan {
    pub start_byte: usize,
    pub end_byte: usize,
    pub start_line: usize,
    /// UTF-8 byte offset within `start_line`.
    pub start_col: usize,
    pub end_line: usize,
    /// UTF-8 byte offset within `end_line`.
    pub end_col: usize,
}

impl MatchSpan {
    pub fn single_line_range(&self) -> Option<(usize, usize, usize)> {
        if self.start_line == self.end_line {
            Some((self.start_line, self.start_col, self.end_col))
        } else {
            None
        }
    }
}

/// State and engine for the Find & Replace bar.
#[derive(Debug, Clone, Default)]
pub struct FindState {
    pub visible: bool,
    pub show_replace: bool,
    pub query: String,
    pub replace_with: String,
    pub case_sensitive: bool,
    pub use_regex: bool,
    pub regex_error: Option<String>,
    pub matches: Vec<MatchSpan>,
    pub current_match: Option<usize>,
}

impl FindState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn build_regex(&self) -> Result<Option<Regex>, String> {
        if self.query.is_empty() {
            return Ok(None);
        }
        let pattern = if self.use_regex {
            self.query.clone()
        } else {
            regex::escape(&self.query)
        };
        RegexBuilder::new(&pattern)
            .case_insensitive(!self.case_sensitive)
            .build()
            .map(Some)
            .map_err(|e| format!("Invalid regex: {e}"))
    }

    /// Recompute all match spans against `text`.
    pub fn update_matches(&mut self, text: &str, preserve_index: bool) {
        self.matches.clear();
        self.regex_error = None;

        let regex = match self.build_regex() {
            Ok(Some(re)) => re,
            Ok(None) => {
                self.current_match = None;
                return;
            }
            Err(err) => {
                self.regex_error = Some(err);
                self.current_match = None;
                return;
            }
        };

        // Precompute line start byte offsets for fast binary-search mapping.
        let mut line_starts = vec![0usize];
        for (idx, b) in text.bytes().enumerate() {
            if b == b'\n' {
                line_starts.push(idx + 1);
            }
        }

        let pos_of = |byte_idx: usize| -> (usize, usize) {
            let line = match line_starts.binary_search(&byte_idx) {
                Ok(l) => l,
                Err(l) => l.saturating_sub(1),
            };
            let col = byte_idx.saturating_sub(line_starts[line]);
            (line, col)
        };

        const MAX_MATCHES: usize = 50_000;
        for m in regex.find_iter(text) {
            if m.start() == m.end() {
                continue;
            }
            let (start_line, start_col) = pos_of(m.start());
            let (end_line, end_col) = pos_of(m.end());
            self.matches.push(MatchSpan {
                start_byte: m.start(),
                end_byte: m.end(),
                start_line,
                start_col,
                end_line,
                end_col,
            });
            if self.matches.len() >= MAX_MATCHES {
                break;
            }
        }

        if self.matches.is_empty() {
            self.current_match = None;
        } else if preserve_index {
            if let Some(idx) = self.current_match {
                self.current_match = Some(idx.min(self.matches.len() - 1));
            } else {
                self.current_match = Some(0);
            }
        } else {
            self.current_match = Some(0);
        }
    }

    /// Select the first match at or after `(cursor_line, cursor_col)`.
    pub fn select_nearest_after(&mut self, cursor_line: usize, cursor_col: usize) {
        if self.matches.is_empty() {
            self.current_match = None;
            return;
        }
        let idx = self
            .matches
            .iter()
            .position(|m| {
                m.start_line > cursor_line
                    || (m.start_line == cursor_line && m.start_col >= cursor_col)
            })
            .unwrap_or(0);
        self.current_match = Some(idx);
    }

    pub fn next_match(&mut self) -> Option<MatchSpan> {
        if self.matches.is_empty() {
            self.current_match = None;
            return None;
        }
        let next = match self.current_match {
            Some(i) => (i + 1) % self.matches.len(),
            None => 0,
        };
        self.current_match = Some(next);
        Some(self.matches[next])
    }

    pub fn prev_match(&mut self) -> Option<MatchSpan> {
        if self.matches.is_empty() {
            self.current_match = None;
            return None;
        }
        let prev = match self.current_match {
            Some(0) | None => self.matches.len() - 1,
            Some(i) => i - 1,
        };
        self.current_match = Some(prev);
        Some(self.matches[prev])
    }

    pub fn active_span(&self) -> Option<MatchSpan> {
        self.current_match.and_then(|i| self.matches.get(i).copied())
    }

    /// Replace the currently selected match in `text`.
    /// Returns `(new_text, replacement_start_byte, replacement_end_byte)`.
    pub fn replace_current(&mut self, text: &str) -> Option<(String, usize, usize)> {
        let span = self.active_span()?;
        let replacement = if self.use_regex {
            let re = self.build_regex().ok()??;
            let slice = text.get(span.start_byte..span.end_byte)?;
            re.replace(slice, self.replace_with.as_str()).into_owned()
        } else {
            self.replace_with.clone()
        };

        let mut new_text = String::with_capacity(text.len() + replacement.len());
        new_text.push_str(&text[..span.start_byte]);
        new_text.push_str(&replacement);
        new_text.push_str(&text[span.end_byte..]);

        let new_end = span.start_byte + replacement.len();
        Some((new_text, span.start_byte, new_end))
    }

    /// Replace all matches in `text`. Returns `(new_text, count)`.
    pub fn replace_all(&mut self, text: &str) -> Option<(String, usize)> {
        let re = self.build_regex().ok()??;
        let count = re.find_iter(text).filter(|m| m.start() < m.end()).count();
        if count == 0 {
            return None;
        }
        let replaced = if self.use_regex {
            re.replace_all(text, self.replace_with.as_str()).into_owned()
        } else {
            re.replace_all(text, regex::NoExpand(self.replace_with.as_str()))
                .into_owned()
        };
        Some((replaced, count))
    }

    pub fn highlight_spec(&self) -> Option<SearchHighlight> {
        if !self.visible || self.query.is_empty() || self.regex_error.is_some() {
            return None;
        }
        Some(SearchHighlight {
            query: self.query.clone(),
            case_sensitive: self.case_sensitive,
            use_regex: self.use_regex,
            active_line_range: self.active_span().and_then(|s| s.single_line_range()),
        })
    }

    pub fn status_label(&self) -> String {
        if let Some(err) = &self.regex_error {
            return err.clone();
        }
        if self.query.is_empty() {
            return String::new();
        }
        match (self.current_match, self.matches.len()) {
            (_, 0) => "No matches".to_string(),
            (Some(idx), total) => format!("{} / {}", idx + 1, total),
            (None, total) => format!("{total} matches"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_find_and_replace() {
        let mut f = FindState::new();
        f.visible = true;
        f.query = "foo".to_string();
        f.replace_with = "bar".to_string();
        let text = "foo Foo foo";
        f.update_matches(text, false);
        assert_eq!(f.matches.len(), 3);

        f.case_sensitive = true;
        f.update_matches(text, false);
        assert_eq!(f.matches.len(), 2);

        let (replaced, count) = f.replace_all(text).unwrap();
        assert_eq!(replaced, "bar Foo bar");
        assert_eq!(count, 2);
    }

    #[test]
    fn regex_capture_replace() {
        let mut f = FindState::new();
        f.visible = true;
        f.use_regex = true;
        f.query = r"(\w+)=(\d+)".to_string();
        f.replace_with = "$1: $2".to_string();
        let text = "a=1 b=22";
        f.update_matches(text, false);
        assert_eq!(f.matches.len(), 2);

        let (replaced, count) = f.replace_all(text).unwrap();
        assert_eq!(replaced, "a: 1 b: 22");
        assert_eq!(count, 2);
    }
}
