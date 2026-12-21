use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::span::{Position, Span};

#[derive(Debug, Clone)]
pub struct SourceFile {
    path: PathBuf,
    text: String,
    line_starts: Vec<usize>,
}

impl SourceFile {
    pub fn new(path: impl Into<PathBuf>, text: impl Into<String>) -> Self {
        let text = text.into();
        let text = match text.strip_prefix('\u{feff}') {
            Some(stripped) => stripped.to_string(),
            None => text,
        };
        let line_starts = compute_line_starts(&text);
        Self {
            path: path.into(),
            text,
            line_starts,
        }
    }

    pub fn read(path: impl Into<PathBuf>) -> io::Result<Self> {
        let path = path.into();
        let text = fs::read_to_string(&path)?;
        Ok(Self::new(path, text))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn len(&self) -> usize {
        self.text.len()
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn line_count(&self) -> usize {
        self.line_starts.len()
    }

    pub fn line_col(&self, offset: usize) -> Position {
        let offset = clamp_to_char_boundary(&self.text, offset);
        let line_index = match self.line_starts.binary_search(&offset) {
            Ok(index) => index,
            Err(index) => index.saturating_sub(1),
        };
        let line_start = self.line_starts[line_index];
        let column = self.text[line_start..offset].chars().count() + 1;
        Position {
            line: line_index + 1,
            column,
        }
    }

    pub fn line_text(&self, line: usize) -> &str {
        if line == 0 || line > self.line_starts.len() {
            return "";
        }
        let start = self.line_starts[line - 1];
        let mut end = if line < self.line_starts.len() {
            self.line_starts[line]
        } else {
            self.text.len()
        };
        while end > start && matches!(self.text.as_bytes()[end - 1], b'\n' | b'\r') {
            end -= 1;
        }
        &self.text[start..end]
    }

    pub fn offset_of_line_col(&self, line: usize, column: usize) -> Option<usize> {
        if line == 0 || line > self.line_starts.len() || column == 0 {
            return None;
        }
        let start = self.line_starts[line - 1];
        let end = if line < self.line_starts.len() {
            self.line_starts[line]
        } else {
            self.text.len()
        };
        let line_text = &self.text[start..end];
        let mut byte_offset = 0;
        for (index, ch) in line_text.chars().enumerate() {
            if index + 1 == column {
                return Some(start + byte_offset);
            }
            byte_offset += ch.len_utf8();
        }
        if column == line_text.chars().count() + 1 {
            let trimmed = line_text.trim_end_matches(['\n', '\r']);
            Some(start + trimmed.len())
        } else {
            None
        }
    }

    pub fn span_of_line(&self, line: usize) -> Option<Span> {
        if line == 0 || line > self.line_starts.len() {
            return None;
        }
        let start = self.line_starts[line - 1];
        let text = self.line_text(line);
        let trimmed = text.trim();
        if trimmed.is_empty() {
            Some(Span::point(start))
        } else {
            let content_start = start + (text.len() - text.trim_start().len());
            Some(Span::new(content_start, content_start + trimmed.len()))
        }
    }

    pub fn span_at(&self, line: usize, column: usize) -> Option<Span> {
        let start = self.offset_of_line_col(line, column)?;
        let ch_len = self.text[start..]
            .chars()
            .next()
            .map(char::len_utf8)
            .unwrap_or(0);
        Some(Span::new(start, start + ch_len))
    }
}

fn compute_line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (index, byte) in text.bytes().enumerate() {
        if byte == b'\n' {
            starts.push(index + 1);
        }
    }
    starts
}

fn clamp_to_char_boundary(text: &str, mut offset: usize) -> usize {
    offset = offset.min(text.len());
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}
