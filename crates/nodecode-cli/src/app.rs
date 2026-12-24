use crate::camera::Camera;
use crate::ffi::{FileNode, ProjectIndex};
use crate::navigation::pick_tile;
use ratatui::layout::Rect;
use std::collections::HashMap;

#[derive(Clone, Copy)]
pub struct TileHit {
    pub node_idx: usize,
    pub rect: Rect,
}

pub struct App {
    pub index: Box<ProjectIndex>,
    pub root_path: String,
    pub rows: Vec<usize>,
    pub matched: Vec<bool>,
    pub first_child: Vec<usize>,
    pub next_sibling: Vec<usize>,
    pub tiles: Vec<TileHit>,
    pub camera: Camera,
    pub source_cache: HashMap<String, Vec<String>>,
    pub selected_node: usize,
    pub focused_dir: usize,
    pub search_mode: bool,
    pub search_query: String,
    pub metrics_scroll: usize,
    pub full_map: bool,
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
        let node_count = index.nodes_slice().len();
        let root_path = index
            .nodes_slice()
            .first()
            .map(|n| n.path_str())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| ".".to_string());
        let mut first_child = vec![usize::MAX; node_count];
        let mut next_sibling = vec![usize::MAX; node_count];
        {
            let nodes = index.nodes_slice();
            for i in 1..node_count {
                let parent = nodes[i].parent_idx as usize;
                if parent < node_count && parent != i {
                    next_sibling[i] = first_child[parent];
                    first_child[parent] = i;
                }
            }
        }
        let mut app = Self {
            index,
            root_path,
            rows: Vec::new(),
            matched: Vec::new(),
            first_child,
            next_sibling,
            tiles: Vec::new(),
            camera: Camera::default(),
            source_cache: HashMap::new(),
            selected_node: 0,
            focused_dir: 0,
            search_mode: false,
            search_query: String::new(),
            metrics_scroll: 0,
            full_map: false,
            running: true,
        };
        app.rebuild_rows();
        app
    }

    pub fn rebuild_rows(&mut self) {
        let query = self.search_query.trim().to_lowercase();
        let has_query = !query.is_empty();
        let node_count = self.index.nodes_slice().len();
        let focused = self.focused_dir.min(node_count.saturating_sub(1));
        if self.focused_dir != focused {
            self.focused_dir = focused;
        }
        let root_lower = if has_query {
            self.root_path.to_lowercase()
        } else {
            String::new()
        };
        let mut matched = vec![false; node_count];
        let mut rows = Vec::new();
        {
            let nodes = self.index.nodes_slice();
            for (idx, node) in nodes.iter().enumerate() {
                let is_match = if !has_query {
                    true
                } else if idx == 0 {
                    root_lower.contains(&query)
                } else {
                    node.name_str().to_lowercase().contains(&query)
                };
                matched[idx] = is_match;
                if is_match && in_focus_subtree(nodes, idx, focused) {
                    rows.push(idx);
                }
            }
        }
        self.matched = matched;
        self.rows = rows;
        if !self.rows.iter().any(|&idx| idx == self.selected_node) {
            self.selected_node = self.rows.first().copied().unwrap_or(focused);
        }
    }

    pub fn selected_row(&self) -> usize {
        self.rows
            .iter()
            .position(|&idx| idx == self.selected_node)
            .unwrap_or(0)
    }

    pub fn move_tile(&mut self, dx: i32, dy: i32) {
        if let Some(next) = pick_tile(&self.tiles, self.selected_node, dx, dy) {
            if next != self.selected_node {
                self.selected_node = next;
                self.metrics_scroll = 0;
            }
        }
    }

    pub fn drill_down(&mut self) {
        let len = self.index.nodes_slice().len();
        if self.selected_node >= len || self.selected_node == self.focused_dir {
            return;
        }
        let is_dir = self.index.nodes_slice()[self.selected_node].is_dir;
        if is_dir {
            self.focused_dir = self.selected_node;
            self.metrics_scroll = 0;
            self.rebuild_rows();
        }
    }

    pub fn focus_selected(&mut self) {
        let len = self.index.nodes_slice().len();
        if self.selected_node >= len {
            return;
        }
        let node = self.index.nodes_slice()[self.selected_node];
        if node.is_dir {
            self.drill_down();
        }
        self.camera.focus_node(&node);
    }

    pub fn zoom_in(&mut self) {
        self.camera.zoom_by(1.4);
    }

    pub fn zoom_out(&mut self) {
        if self.camera.zoom > 1.01 {
            self.camera.zoom_by(1.0 / 1.4);
        } else {
            self.step_up();
            self.camera.reset();
        }
    }

    pub fn pan_camera(&mut self, dx: f32, dy: f32) {
        self.camera.pan(dx, dy);
    }

    pub fn reset_camera(&mut self) {
        self.camera.reset();
    }

    pub fn step_up(&mut self) {
        let len = self.index.nodes_slice().len();
        if self.focused_dir == 0 || self.focused_dir >= len {
            return;
        }
        let parent = self.index.nodes_slice()[self.focused_dir].parent_idx;
        let target = if parent == u32::MAX {
            0
        } else {
            (parent as usize).min(len.saturating_sub(1))
        };
        self.focused_dir = target;
        self.selected_node = target;
        self.metrics_scroll = 0;
        self.rebuild_rows();
    }

    pub fn toggle_full_map(&mut self) {
        self.full_map = !self.full_map;
        self.metrics_scroll = 0;
        self.tiles.clear();
    }

    pub fn scroll_metrics(&mut self, delta: i32) {
        if delta < 0 {
            self.metrics_scroll = self.metrics_scroll.saturating_sub((-delta) as usize);
        } else {
            self.metrics_scroll = self.metrics_scroll.saturating_add(delta as usize);
        }
    }

    pub fn open_search(&mut self) {
        self.search_mode = true;
        self.search_query.clear();
        self.metrics_scroll = 0;
        self.rebuild_rows();
    }

    pub fn close_search(&mut self, apply: bool) {
        self.search_mode = false;
        if !apply {
            self.search_query.clear();
        }
        self.metrics_scroll = 0;
        self.rebuild_rows();
    }

    pub fn clear_filter(&mut self) {
        if !self.search_query.is_empty() {
            self.search_query.clear();
            self.metrics_scroll = 0;
            self.rebuild_rows();
        }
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
