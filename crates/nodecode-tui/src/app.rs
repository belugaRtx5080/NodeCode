use nodecode_core::buffer::TextBuffer;
use nodecode_core::format::{format_bytes, format_commas};
use nodecode_core::runner::run_file;
use nodecode_core::stats::{Period, StatsStore};
use nodecode_core::tree::{scan_workspace, TreeEntry};
use std::io;
use std::path::Path;

#[derive(PartialEq, Eq)]
pub enum Focus {
    Editor,
    Tree,
}

pub struct App {
    pub buffer: TextBuffer,
    pub store: StatsStore,
    pub entries: Vec<TreeEntry>,
    pub tree_idx: usize,
    pub focus: Focus,
    pub show_stats: bool,
    pub selected_period: Period,
    pub ext: String,
    pub row: usize,
    pub col: usize,
    pub scroll_y: usize,
    pub status_msg: String,
    pub runner_output: Option<(String, String)>,
}

impl App {
    pub fn new(path: Option<String>) -> io::Result<Self> {
        let store = StatsStore::default_store()?;
        let entries = scan_workspace(".", 3);
        let hint = "Ctrl+E: Files | Ctrl+T: Stats | F5: Run | Ctrl+S: Save | Ctrl+Q: Quit".to_string();

        let (buffer, ext) = match path {
            Some(p) => {
                let ext = Path::new(&p)
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("rs")
                    .to_string();
                let buf = TextBuffer::from_file(&p).unwrap_or_else(|_| {
                    let mut b = TextBuffer::empty();
                    b.path = Some(p.into());
                    b
                });
                (buf, ext)
            }
            None => {
                let mut b = TextBuffer::empty();
                b.path = Some("scratch.rs".into());
                (b, "rs".into())
            }
        };

        Ok(Self {
            buffer,
            store,
            entries,
            tree_idx: 0,
            focus: Focus::Editor,
            show_stats: false,
            selected_period: Period::AllTime,
            ext,
            row: 0,
            col: 0,
            scroll_y: 0,
            status_msg: hint,
            runner_output: None,
        })
    }

    pub fn open_path(&mut self, path: &Path) {
        if let Ok(buf) = TextBuffer::from_file(path) {
            self.ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("rs")
                .to_string();
            self.buffer = buf;
            self.row = 0;
            self.col = 0;
            self.scroll_y = 0;
            self.focus = Focus::Editor;
            self.status_msg = format!("Opened {}", path.display());
        }
    }

    pub fn clamp_col(&mut self) {
        let max_col = self.buffer.lines.get(self.row).map(|l| l.len()).unwrap_or(0);
        if self.col > max_col {
            self.col = max_col;
        }
    }

    pub fn save(&mut self) {
        match self.buffer.save() {
            Ok((added_lines, added_bytes)) => {
                let _ = self.store.record(added_lines, added_bytes);
                self.entries = scan_workspace(".", 3);
                self.status_msg = format!(
                    "Saved! +{} lines (+{}) logged",
                    format_commas(added_lines),
                    format_bytes(added_bytes)
                );
            }
            Err(e) => self.status_msg = format!("Save error: {e}"),
        }
    }

    pub fn execute_current(&mut self) {
        self.save();
        let Some(ref path) = self.buffer.path else {
            return;
        };
        let res = run_file(path);
        let status = if res.success { "OK" } else { "ERR" };
        let title = format!(
            " RUNNER [{} │ {} ms] (Esc to close) ",
            status,
            format_commas(res.duration_ms as u64)
        );
        self.runner_output = Some((title, res.output));
    }
}
