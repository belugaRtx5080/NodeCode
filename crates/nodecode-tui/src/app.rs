use nodecode_core::buffer::TextBuffer;
use nodecode_core::format::{format_bytes, format_commas};
use nodecode_core::runner::run_file;
use nodecode_core::search::{find_all, SearchMatch};
use nodecode_core::stats::{Period, StatsStore};
use nodecode_core::tree::{scan_workspace, TreeEntry};
use ratatui::layout::Rect;
use std::fs;
use std::io;
use std::path::Path;

#[derive(PartialEq, Eq)]
pub enum Focus {
    Editor,
    Tree,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ModalMode {
    NewFile,
    Find,
}

#[derive(Default, Clone, Copy)]
pub struct Hitboxes {
    pub btn_new: Rect,
    pub btn_find: Rect,
    pub btn_files: Rect,
    pub btn_stats: Rect,
    pub btn_run: Rect,
    pub btn_undo: Rect,
    pub btn_save: Rect,
    pub btn_quit: Rect,
    pub tree_area: Rect,
    pub editor_area: Rect,
    pub period_cards: [Rect; 4],
}

pub struct App {
    pub buffer: TextBuffer,
    pub store: StatsStore,
    pub entries: Vec<TreeEntry>,
    pub tree_idx: usize,
    pub focus: Focus,
    pub show_stats: bool,
    pub selected_period: Period,
    pub modal: Option<ModalMode>,
    pub modal_input: String,
    pub search_matches: Vec<SearchMatch>,
    pub search_idx: usize,
    pub ext: String,
    pub row: usize,
    pub col: usize,
    pub scroll_y: usize,
    pub status_msg: String,
    pub runner_output: Option<(String, String)>,
    pub hitboxes: Hitboxes,
}

impl App {
    pub fn new(path: Option<String>) -> io::Result<Self> {
        let store = StatsStore::default_store()?;
        let entries = scan_workspace(".", 3);
        let hint = "Click top buttons or F1:Stats F2:Files F3:Undo F4:Find F5:Run".to_string();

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
            modal: None,
            modal_input: String::new(),
            search_matches: Vec::new(),
            search_idx: 0,
            ext,
            row: 0,
            col: 0,
            scroll_y: 0,
            status_msg: hint,
            runner_output: None,
            hitboxes: Hitboxes::default(),
        })
    }

    pub fn open_modal(&mut self, mode: ModalMode) {
        self.show_stats = false;
        self.modal = Some(mode);
        self.modal_input.clear();
    }

    pub fn submit_modal(&mut self) {
        let Some(mode) = self.modal else { return };
        let input = self.modal_input.trim().to_string();
        match mode {
            ModalMode::NewFile => {
                self.modal = None;
                if input.is_empty() {
                    return;
                }
                let path = Path::new(&input);
                if let Some(parent) = path.parent()
                    && !parent.as_os_str().is_empty()
                {
                    let _ = fs::create_dir_all(parent);
                }
                if !path.exists() {
                    let _ = fs::write(path, "");
                }
                self.entries = scan_workspace(".", 3);
                self.open_path(path);
            }
            ModalMode::Find => {
                if input.is_empty() {
                    self.modal = None;
                    return;
                }
                self.search_matches = find_all(&self.buffer.lines, &input);
                if self.search_matches.is_empty() {
                    self.status_msg = format!("No matches for '{input}'");
                } else {
                    self.search_idx %= self.search_matches.len();
                    let m = self.search_matches[self.search_idx];
                    self.row = m.row;
                    self.col = m.col;
                    self.status_msg = format!(
                        "Match {}/{} for '{}'",
                        self.search_idx + 1,
                        self.search_matches.len(),
                        input
                    );
                    self.search_idx = (self.search_idx + 1) % self.search_matches.len();
                }
            }
        }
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
            self.show_stats = false;
            self.search_matches.clear();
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

    pub fn undo(&mut self) {
        if let Some((r, c)) = self.buffer.undo(self.row, self.col) {
            self.row = r;
            self.col = c;
            self.status_msg = "Undo applied".into();
        }
    }

    pub fn redo(&mut self) {
        if let Some((r, c)) = self.buffer.redo(self.row, self.col) {
            self.row = r;
            self.col = c;
            self.status_msg = "Redo applied".into();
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
