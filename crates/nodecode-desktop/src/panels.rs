use crate::actions::open_path;
use crate::canvas::ViewportState;
use crate::colormode::node_depth;
use crate::ffi::{fmt_mb_spaced, fmt_u64_spaced, ProjectIndex};
use crate::palette::lang_signature_color;
use crate::profiler::ProfilerState;
use crate::theme::{
    subtle_button, BG_CONTROL, BG_CONTROL_HOVER, TEXT_ACTIVE, TEXT_DIM, TEXT_MUTED,
};
use egui::{Align2, Color32, FontId, Pos2, RichText, ScrollArea, Ui, Vec2};

const TREE_ROW_H: f32 = 17.0;

pub struct UiPanelsState {
    pub active_path: String,
    pub new_path_input: String,
    pub show_profiler: bool,
    pub show_startup_details: bool,
    pub cpu_frame_ms: f64,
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
        }
    }
}

pub fn draw_left_file_navigator(
    ui: &mut Ui,
    index: &ProjectIndex,
    panel_state: &mut UiPanelsState,
    viewport: &mut ViewportState,
    pending_scan_path: &mut Option<String>,
) {
    ui.horizontal(|ui| {
        let button_w = 76.0;
        let input_w = (ui.available_width() - button_w - 6.0).max(48.0);
        ui.add(
            egui::TextEdit::singleline(&mut panel_state.new_path_input)
                .desired_width(input_w)
                .font(egui::TextStyle::Monospace),
        );
        if subtle_button(ui, "[ Open ]", false).clicked() {
            let trimmed = panel_state.new_path_input.trim().to_string();
            if !trimmed.is_empty() && std::path::Path::new(&trimmed).exists() {
                panel_state.new_path_input = trimmed.clone();
                *pending_scan_path = Some(trimmed);
            }
        }
    });
    ui.add_space(6.0);
    ui.separator();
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
                    .rect_filled(rect, 0.0, Color32::from_rgb(0x2A, 0x2F, 0x4C));
            } else if response.hovered() {
                ui.painter().rect_filled(rect, 0.0, BG_CONTROL_HOVER);
            }
            let depth = node_depth(nodes, idx);
            let name = if idx == 0 { "root".to_string() } else { node.name_str() };
            let row = format!("{}{}  |  {}", "  ".repeat(depth), name, fmt_mb_spaced(node.bytes));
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
            draw_metrics_contents(ui, index, panel_state, viewport, profiler);
        });
}

fn draw_metrics_contents(
    ui: &mut Ui,
    index: &ProjectIndex,
    panel_state: &UiPanelsState,
    viewport: &ViewportState,
    profiler: &ProfilerState,
) {
    ui.label(
        RichText::new("CODE METRICS")
            .monospace()
            .strong()
            .color(TEXT_ACTIVE),
    );
    ui.add_space(6.0);
    let total_lines =
        index.total_code_lines + index.total_comment_lines + index.total_blank_lines;
    let denom = total_lines.max(1) as f64;
    let code_pct = (index.total_code_lines as f64 / denom) * 100.0;
    let comm_pct = (index.total_comment_lines as f64 / denom) * 100.0;
    let blank_pct = (index.total_blank_lines as f64 / denom) * 100.0;

    egui::Grid::new("summary_metrics_grid")
        .num_columns(2)
        .spacing([12.0, 4.0])
        .show(ui, |ui| {
            let rows: [(&str, String); 5] = [
                ("Total Size", fmt_mb_spaced(index.total_bytes)),
                ("Files / Dirs", format!("{} / {}", fmt_u64_spaced(index.total_files), fmt_u64_spaced(index.total_dirs))),
                ("Pure Code", format!("{} ({:.1}%)", fmt_u64_spaced(index.total_code_lines), code_pct)),
                ("Comments", format!("{} ({:.1}%)", fmt_u64_spaced(index.total_comment_lines), comm_pct)),
                ("Blank Lines", format!("{} ({:.1}%)", fmt_u64_spaced(index.total_blank_lines), blank_pct)),
            ];
            for (label, value) in rows {
                ui.label(RichText::new(label).monospace().color(TEXT_MUTED));
                ui.label(RichText::new(value).monospace().color(TEXT_ACTIVE));
                ui.end_row();
            }
        });

    ui.add_space(8.0);
    ui.separator();
    ui.label(
        RichText::new("LANGUAGES")
            .monospace()
            .strong()
            .color(TEXT_ACTIVE),
    );
    ui.add_space(4.0);
    let max_lang_bytes = index.langs[..index.lang_count]
        .iter()
        .map(|l| l.bytes)
        .max()
        .unwrap_or(1)
        .max(1);
    for i in 0..index.lang_count {
        let lang = &index.langs[i];
        let name = lang.name_str();
        let sig = lang_signature_color(&name);
        let ratio = (lang.bytes as f32 / max_lang_bytes as f32).clamp(0.02, 1.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("{:<11}", name))
                    .monospace()
                    .size(11.0)
                    .color(TEXT_ACTIVE),
            );
            ui.label(
                RichText::new(format!(
                    "{} loc | {}",
                    fmt_u64_spaced(lang.code_lines),
                    fmt_mb_spaced(lang.bytes)
                ))
                .monospace()
                .size(10.5)
                .color(TEXT_MUTED),
            );
        });
        let (bar_rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 3.0), egui::Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(bar_rect, 0.0, BG_CONTROL);
        let fill_w = (bar_rect.width() * ratio).max(1.0);
        let fill_rect = egui::Rect::from_min_size(bar_rect.min, Vec2::new(fill_w, 3.0));
        painter.rect_filled(fill_rect, 0.0, sig);
        ui.add_space(3.0);
    }

    if let Some(sel_idx) = viewport.selected_node {
        let nodes = index.nodes_slice();
        if let Some(node) = nodes.get(sel_idx) {
            ui.add_space(6.0);
            ui.separator();
            ui.label(
                RichText::new("SELECTED NODE")
                    .monospace()
                    .strong()
                    .color(TEXT_ACTIVE),
            );
            ui.label(
                RichText::new(node.path_str())
                    .monospace()
                    .size(10.5)
                    .color(TEXT_ACTIVE),
            );
            let detail = format!(
                "Size: {} | Code: {} | Comm: {} | Blank: {}",
                fmt_mb_spaced(node.bytes),
                fmt_u64_spaced(node.code_lines),
                fmt_u64_spaced(node.comment_lines),
                fmt_u64_spaced(node.blank_lines)
            );
            ui.label(RichText::new(detail).monospace().size(10.5).color(TEXT_MUTED));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if subtle_button(ui, "[ Copy Path ]", false).clicked() {
                    ui.ctx().copy_text(node.path_str());
                }
                if subtle_button(ui, "[ Open File ]", false).clicked() {
                    open_path(&node.path_str());
                }
            });
        }
    }

    if panel_state.show_profiler {
        crate::profiler_overlay::draw_profiler_module(
            ui,
            index,
            panel_state,
            viewport,
            profiler,
        );
    }
}
