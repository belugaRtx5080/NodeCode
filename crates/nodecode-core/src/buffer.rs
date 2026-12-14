use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone)]
struct Snapshot {
    lines: Vec<String>,
    row: usize,
    col: usize,
}

pub struct TextBuffer {
    pub path: Option<PathBuf>,
    pub lines: Vec<String>,
    saved_lines: u64,
    saved_bytes: u64,
    undo_stack: Vec<Snapshot>,
    redo_stack: Vec<Snapshot>,
}

impl TextBuffer {
    pub fn empty() -> Self {
        Self {
            path: None,
            lines: vec![String::new()],
            saved_lines: 0,
            saved_bytes: 0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn from_file(path: impl AsRef<Path>) -> std::io::Result<Self> {
        let path_buf = path.as_ref().to_path_buf();
        let content = fs::read_to_string(&path_buf)?;
        let mut lines: Vec<String> = content.lines().map(String::from).collect();
        if lines.is_empty() {
            lines.push(String::new());
        }
        let saved_lines = lines.len() as u64;
        let saved_bytes = content.len() as u64;
        Ok(Self {
            path: Some(path_buf),
            lines,
            saved_lines,
            saved_bytes,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        })
    }

    pub fn push_undo(&mut self, row: usize, col: usize) {
        if self.undo_stack.len() >= 200 {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(Snapshot {
            lines: self.lines.clone(),
            row,
            col,
        });
        self.redo_stack.clear();
    }

    pub fn undo(&mut self, cur_row: usize, cur_col: usize) -> Option<(usize, usize)> {
        let prev = self.undo_stack.pop()?;
        self.redo_stack.push(Snapshot {
            lines: self.lines.clone(),
            row: cur_row,
            col: cur_col,
        });
        self.lines = prev.lines;
        Some((prev.row, prev.col))
    }

    pub fn redo(&mut self, cur_row: usize, cur_col: usize) -> Option<(usize, usize)> {
        let next = self.redo_stack.pop()?;
        self.undo_stack.push(Snapshot {
            lines: self.lines.clone(),
            row: cur_row,
            col: cur_col,
        });
        self.lines = next.lines;
        Some((next.row, next.col))
    }

    /// Inserts a character (with auto-closing pairs) and returns new column
    pub fn insert_char(&mut self, row: usize, col: usize, ch: char) -> usize {
        self.push_undo(row, col);
        if let Some(line) = self.lines.get_mut(row) {
            let idx = col.min(line.len());
            let closing = match ch {
                '(' => Some(')'),
                '[' => Some(']'),
                '{' => Some('}'),
                '"' => Some('"'),
                _ => None,
            };
            line.insert(idx, ch);
            if let Some(close_ch) = closing {
                line.insert(idx + 1, close_ch);
            }
            return idx + 1;
        }
        col
    }

    /// Splits the line with smart auto-indent and returns (new_row, new_col)
    pub fn insert_newline(&mut self, row: usize, col: usize) -> (usize, usize) {
        self.push_undo(row, col);
        if let Some(line) = self.lines.get_mut(row) {
            let idx = col.min(line.len());
            let base_indent: String = line.chars().take_while(|c| *c == ' ').collect();
            let trimmed = line[..idx].trim_end();
            let extra = if trimmed.ends_with('{') || trimmed.ends_with('[') || trimmed.ends_with('(') {
                "    "
            } else {
                ""
            };
            let rest = line.split_off(idx);
            let new_line = format!("{}{}{}", base_indent, extra, rest);
            let new_col = base_indent.len() + extra.len();
            self.lines.insert(row + 1, new_line);
            return (row + 1, new_col);
        }
        (row, col)
    }

    /// Deletes one character backward; returns updated (row, col)
    pub fn backspace(&mut self, row: usize, col: usize) -> (usize, usize) {
        self.push_undo(row, col);
        if col > 0 {
            if let Some(line) = self.lines.get_mut(row) {
                let idx = col.min(line.len());
                if idx > 0 {
                    line.remove(idx - 1);
                    return (row, idx - 1);
                }
            }
        } else if row > 0 {
            let current = self.lines.remove(row);
            let prev_len = self.lines[row - 1].len();
            self.lines[row - 1].push_str(&current);
            return (row - 1, prev_len);
        }
        (row, col)
    }

    pub fn total_lines(&self) -> u64 {
        self.lines.len() as u64
    }

    pub fn total_bytes(&self) -> u64 {
        let text_bytes: u64 = self.lines.iter().map(|l| l.len() as u64).sum();
        let newlines = self.lines.len().saturating_sub(1) as u64;
        text_bytes + newlines
    }

    /// Saves the buffer and returns (new_lines_written, new_bytes_written)
    pub fn save(&mut self) -> std::io::Result<(u64, u64)> {
        let Some(ref path) = self.path else {
            return Err(std::io::Error::other("No file path set"));
        };
        let joined = self.lines.join("\n");
        fs::write(path, &joined)?;

        let current_lines = self.total_lines();
        let current_bytes = self.total_bytes();
        let added_lines = current_lines.saturating_sub(self.saved_lines);
        let added_bytes = current_bytes.saturating_sub(self.saved_bytes);

        self.saved_lines = current_lines;
        self.saved_bytes = current_bytes;
        Ok((added_lines, added_bytes))
    }
}
