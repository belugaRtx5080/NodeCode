use crate::canvas::ViewportState;
use crate::colormode::node_depth;
use crate::ffi::{fmt_mb_spaced, ProjectIndex};
use crate::profiler::ProfilerState;
use crate::theme::{BG_CONTROL_HOVER, TEXT_ACTIVE, TEXT_DIM, TEXT_MUTED};
use egui::{Align2, Color32, FontId, Pos2, RichText, ScrollArea, Ui, Vec2};

const TREE_ROW_H: f32 = 17.0;

pub struct UiPanelsState {
    pub active_path: String,
    pub new_path_input: String,
    pub show_profiler: bool,
    pub show_startup_details: bool,
    pub cpu_frame_ms: f64,
    pub gpu_info: String,
    tree_rows: Vec<usize>,
    tree_key: (usize, usize, String),
}

impl Default for UiPanelsState {
    fn default() -> Self {
        let cwd = std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|_| ".".to_string());
        Self {
            active_path: cwd.clone(),
            new_path_input: cwd,
            show_profiler: true,
            show_startup_details: false,
            cpu_frame_ms: 0.0,
            gpu_info: String::new(),
            tree_rows: Vec::new(),
            tree_key: (0, 0, String::new()),
        }
    }
}

impl UiPanelsState {
    fn sync_tree_rows(&mut self, index: &ProjectIndex, query: &str) {
        let key = (index.nodes as usize, index.node_count, query.to_string());
        if self.tree_key == key {
            return;
        }
        self.tree_key = key;
        let nodes = index.nodes_slice();
        if query.trim().is_empty() {
            self.tree_rows = (0..nodes.len()).collect();
            return;
        }
        let lower = query.trim().to_lowercase();
        let mut visible = vec![false; nodes.len()];
        for (idx, node) in nodes.iter().enumerate() {
            if idx == 0 {
                continue;
            }
            if node.name_str().to_lowercase().contains(&lower) {
                let mut cur = idx;
                while cur < nodes.len() && !visible[cur] {
                    visible[cur] = true;
                    if cur == 0 {
                        break;
                    }
                    let parent = nodes[cur].parent_idx;
                    if parent == u32::MAX || parent as usize >= nodes.len() {
                        break;
                    }
                    cur = parent as usize;
                }
            }
        }
        self.tree_rows = visible
            .iter()
            .enumerate()
            .filter_map(|(idx, keep)| (*keep).then_some(idx))
            .collect();
    }
}

pub fn draw_left_file_navigator(
    ui: &mut Ui,
    index: &ProjectIndex,
    panel_state: &mut UiPanelsState,
    viewport: &mut ViewportState,
) {
    ui.add_space(4.0);
    ui.label(
        RichText::new("DIRECTORY TREE")
            .monospace()
            .strong()
            .color(TEXT_ACTIVE),
    );
    ui.add_space(4.0);
    panel_state.sync_tree_rows(index, &viewport.search_query);
    let nodes = index.nodes_slice();
    let rows = &panel_state.tree_rows;
    let prev_spacing = ui.spacing().item_spacing.y;
    ui.spacing_mut().item_spacing.y = 0.0;
    let scroll_offset = if viewport.scroll_tree_to_selected {
        viewport.selected_node.and_then(|sel| {
            rows.iter()
                .position(|&idx| idx == sel)
                .map(|row| (row as f32 * TREE_ROW_H - 72.0).max(0.0))
        })
    } else {
        None
    };
    let mut scroll = ScrollArea::vertical()
        .id_salt("dir_tree_scroll")
        .auto_shrink([false, false]);
    if let Some(offset) = scroll_offset {
        scroll = scroll.vertical_scroll_offset(offset);
    }
    scroll.show_rows(ui, TREE_ROW_H, rows.len(), |ui, range| {
        for row_idx in range {
            let idx = rows[row_idx];
            let node = &nodes[idx];
            let selected = viewport.selected_node == Some(idx);
            let (rect, response) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), TREE_ROW_H),
                egui::Sense::click(),
            );
            if selected {
                ui.painter()
                    .rect_filled(rect, 0.0, Color32::from_rgb(0x26, 0x2A, 0x36));
            } else if response.hovered() {
                ui.painter().rect_filled(rect, 0.0, BG_CONTROL_HOVER);
            }
            let depth = node_depth(nodes, idx);
            let name = if idx == 0 {
                "root".to_string()
            } else {
                node.name_str()
            };
            let row = format!(
                "{}{}  |  {}",
                "  ".repeat(depth),
                name,
                fmt_mb_spaced(node.bytes)
            );
            let color = if selected {
                TEXT_ACTIVE
            } else if node.is_dir {
                TEXT_MUTED
            } else {
                TEXT_DIM
            };
            ui.painter()
                .with_clip_rect(rect.intersect(ui.clip_rect()))
                .text(
                    Pos2::new(rect.min.x + 4.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    row,
                    FontId::monospace(10.5),
                    color,
                );
            if response.clicked() {
                viewport.selected_node = Some(idx);
                viewport.scroll_tree_to_selected = false;
                let focus_idx = if node.is_dir {
                    idx
                } else if node.parent_idx != u32::MAX && (node.parent_idx as usize) < nodes.len() {
                    node.parent_idx as usize
                } else {
                    0
                };
                viewport.focused_dir_idx = focus_idx;
                let focus_node = nodes.get(focus_idx).copied().unwrap_or(*node);
                viewport.focus_node(&focus_node, viewport.last_layout_size);
            }
        }
    });
    ui.spacing_mut().item_spacing.y = prev_spacing;
    if scroll_offset.is_some() {
        viewport.scroll_tree_to_selected = false;
    }
}

pub fn draw_right_metrics_panel(
    ui: &mut Ui,
    index: &ProjectIndex,
    panel_state: &mut UiPanelsState,
    viewport: &ViewportState,
    profiler: &ProfilerState,
) {
    ScrollArea::vertical()
        .id_salt("right_metrics_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            crate::inspector::draw_inspector(ui, index, panel_state, viewport);
            if panel_state.show_profiler {
                crate::profiler_overlay::draw_profiler_module(
                    ui,
                    index,
                    panel_state,
                    viewport,
                    profiler,
                );
            }
        });
}
