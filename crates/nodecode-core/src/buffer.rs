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

    fn normalize_range(&self, r1: usize, c1: usize, r2: usize, c2: usize) -> ((usize, usize), (usize, usize)) {
        let max_r = self.lines.len().saturating_sub(1);
        let r1 = r1.min(max_r);
        let r2 = r2.min(max_r);
        let c1 = c1.min(self.lines[r1].len());
        let c2 = c2.min(self.lines[r2].len());
        if (r1, c1) <= (r2, c2) { ((r1, c1), (r2, c2)) } else { ((r2, c2), (r1, c1)) }
    }

    pub fn extract_range(&self, r1: usize, c1: usize, r2: usize, c2: usize) -> String {
        if self.lines.is_empty() { return String::new(); }
        let ((sr, sc), (er, ec)) = self.normalize_range(r1, c1, r2, c2);
        if sr == er {
            return self.lines[sr][sc..ec].to_string();
        }
        let mut out = String::from(&self.lines[sr][sc..]);
        for r in (sr + 1)..er {
            out.push('\n');
            out.push_str(&self.lines[r]);
        }
        out.push('\n');
        out.push_str(&self.lines[er][..ec]);
        out
    }

    pub fn delete_range(&mut self, r1: usize, c1: usize, r2: usize, c2: usize) -> (usize, usize) {
        if self.lines.is_empty() { return (0, 0); }
        let ((sr, sc), (er, ec)) = self.normalize_range(r1, c1, r2, c2);
        if (sr, sc) == (er, ec) { return (sr, sc); }
        self.push_undo(sr, sc);
        let tail = self.lines[er][ec..].to_string();
        self.lines[sr].truncate(sc);
        self.lines[sr].push_str(&tail);
        if er > sr {
            self.lines.drain((sr + 1)..=er);
        }
        (sr, sc)
    }

    pub fn insert_text(&mut self, mut row: usize, mut col: usize, text: &str) -> (usize, usize) {
        self.push_undo(row, col);
        let clean = text.replace("\r\n", "\n").replace('\r', "\n");
        let parts: Vec<&str> = clean.split('\n').collect();
        if parts.is_empty() || row >= self.lines.len() { return (row, col); }

        let idx = col.min(self.lines[row].len());
        let tail = self.lines[row].split_off(idx);
        self.lines[row].push_str(parts[0]);

        if parts.len() == 1 {
            col = self.lines[row].len();
            self.lines[row].push_str(&tail);
            return (row, col);
        }

        for part in &parts[1..parts.len() - 1] {
            row += 1;
            self.lines.insert(row, (*part).to_string());
        }
        row += 1;
        let last_part = parts[parts.len() - 1];
        col = last_part.len();
        self.lines.insert(row, format!("{}{}", last_part, tail));
        (row, col)
    }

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
