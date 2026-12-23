use crate::ffi::{FileNode, ProjectIndex};

pub struct App {
    pub index: Box<ProjectIndex>,
    pub root_path: String,
    pub rows: Vec<usize>,
    pub selected: usize,
    pub focused_dir: usize,
    pub active_panel: usize,
    pub search_mode: bool,
    pub search_query: String,
    pub metrics_scroll: usize,
    pub running: bool,
}

pub fn in_focus_subtree(nodes: &[FileNode], idx: usize, focused_idx: usize) -> bool {
    if focused_idx == 0 || focused_idx >= nodes.len() || idx == focused_idx {
        return true;
    }
    let mut cur = idx;
    while cur < nodes.len() && cur != 0 {
        let parent = nodes[cur].parent_idx;
        if parent == u32::MAX {
            return false;
        }
        let p = parent as usize;
        if p == focused_idx {
            return true;
        }
        if p >= nodes.len() || p == cur {
            return false;
        }
        cur = p;
    }
    false
}

pub fn node_depth(nodes: &[FileNode], idx: usize) -> usize {
    let mut depth = 0usize;
    let mut cur = idx;
    while cur < nodes.len() && cur != 0 {
        let parent = nodes[cur].parent_idx;
        if parent == u32::MAX {
            break;
        }
        let p = parent as usize;
        if p >= nodes.len() || p == cur {
            break;
        }
        depth += 1;
        cur = p;
    }
    depth
}

impl App {
    pub fn new(index: Box<ProjectIndex>) -> Self {
        let root_path = index
            .nodes_slice()
            .first()
            .map(|n| n.path_str())
            .unwrap_or_else(|| ".".to_string());
        let mut app = Self {
            index,
            root_path,
            rows: Vec::new(),
            selected: 0,
            focused_dir: 0,
            active_panel: 0,
            search_mode: false,
            search_query: String::new(),
            metrics_scroll: 0,
            running: true,
        };
        app.rebuild_rows();
        app
    }

    pub fn rebuild_rows(&mut self) {
        let query = self.search_query.trim().to_lowercase();
        let has_query = !query.is_empty();
        let focused = self.focused_dir;
        let nodes = self.index.nodes_slice();
        let mut rows = Vec::new();
        for (idx, node) in nodes.iter().enumerate() {
            if !in_focus_subtree(nodes, idx, focused) {
                continue;
            }
            if has_query {
                let name = if idx == 0 {
                    self.root_path.to_lowercase()
                } else {
                    node.name_str().to_lowercase()
                };
                if !name.contains(&query) {
                    continue;
                }
            }
            rows.push(idx);
        }
        self.rows = rows;
        if self.selected >= self.rows.len() {
            self.selected = self.rows.len().saturating_sub(1);
        }
    }

    pub fn move_selection(&mut self, delta: i32) {
        if self.active_panel == 0 {
            if self.rows.is_empty() {
                return;
            }
            let max_idx = self.rows.len() - 1;
            let next = (self.selected as i32 + delta).clamp(0, max_idx as i32);
            self.selected = next as usize;
        } else if delta < 0 {
            self.metrics_scroll = self.metrics_scroll.saturating_sub((-delta) as usize);
        } else {
            self.metrics_scroll = self.metrics_scroll.saturating_add(delta as usize);
        }
    }

    pub fn drill_down(&mut self) {
        if self.active_panel != 0 {
            return;
        }
        let Some(&node_idx) = self.rows.get(self.selected) else {
            return;
        };
        let is_dir = self
            .index
            .nodes_slice()
            .get(node_idx)
            .map(|n| n.is_dir)
            .unwrap_or(false);
        if is_dir {
            self.focused_dir = node_idx;
            self.selected = 0;
            self.metrics_scroll = 0;
            self.rebuild_rows();
        }
    }

    pub fn step_up(&mut self) {
        if self.focused_dir == 0 {
            return;
        }
        let target = {
            let nodes = self.index.nodes_slice();
            let parent = nodes[self.focused_dir].parent_idx;
            if parent == u32::MAX {
                0
            } else {
                (parent as usize).min(nodes.len().saturating_sub(1))
            }
        };
        self.focused_dir = target;
        self.rebuild_rows();
        if let Some(pos) = self.rows.iter().position(|&i| i == target) {
            self.selected = pos;
        } else {
            self.selected = 0;
        }
    }

    pub fn toggle_panel(&mut self) {
        self.active_panel = (self.active_panel + 1) % 2;
    }

    pub fn open_search(&mut self) {
        self.search_mode = true;
        self.search_query.clear();
        self.selected = 0;
        self.metrics_scroll = 0;
        self.rebuild_rows();
    }

    pub fn close_search(&mut self, apply: bool) {
        self.search_mode = false;
        if !apply {
            self.search_query.clear();
        }
        self.selected = 0;
        self.rebuild_rows();
    }

    pub fn focused_path(&self) -> String {
        if self.focused_dir == 0 {
            return self.root_path.clone();
        }
        self.index
            .nodes_slice()
            .get(self.focused_dir)
            .map(|n| n.path_str())
            .unwrap_or_else(|| self.root_path.clone())
    }
}
