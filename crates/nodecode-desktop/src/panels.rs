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
        }
    }
}

pub fn draw_left_file_navigator(
    ui: &mut Ui,
    index: &ProjectIndex,
    _panel_state: &mut UiPanelsState,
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
    let nodes = index.nodes_slice();
    let prev_spacing = ui.spacing().item_spacing.y;
    ui.spacing_mut().item_spacing.y = 0.0;
    let scroll_offset = if viewport.scroll_tree_to_selected {
        viewport
            .selected_node
            .map(|sel| (sel as f32 * TREE_ROW_H - 72.0).max(0.0))
    } else {
        None
    };
    let mut scroll = ScrollArea::vertical()
        .id_salt("dir_tree_scroll")
        .auto_shrink([false, false]);
    if let Some(offset) = scroll_offset {
        scroll = scroll.vertical_scroll_offset(offset);
    }
    scroll.show_rows(ui, TREE_ROW_H, nodes.len(), |ui, range| {
        for idx in range {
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
