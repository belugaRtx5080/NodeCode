use crate::canvas::ViewportState;
use crate::compare::CompareState;
use crate::ffi::{fmt_size_human, fmt_u64_spaced, ProjectIndex};
use crate::navigation::{focus_dir, step_up_dir};
use crate::panels::UiPanelsState;
use crate::prep_overlay::PrepProgress;
use crate::theme::{subtle_button, BG_BAR, BORDER, TEXT_ACTIVE, TEXT_MUTED};
use egui::{Align2, Margin, RichText, Stroke, Vec2};

#[derive(Default)]
pub struct HeaderUiState {
    pub area_all: bool,
    pub show_open_dialog: bool,
}

fn clip_path(path: &str, max_chars: usize) -> String {
    if path.chars().count() <= max_chars {
        return path.to_string();
    }
    let skip = path.chars().count() - max_chars.saturating_sub(3);
    let tail: String = path.chars().skip(skip).collect();
    format!("...{}", tail)
}

fn effective_view_size(viewport: &ViewportState) -> Vec2 {
    if viewport.last_layout_size.x > 16.0 && viewport.last_layout_size.y > 16.0 {
        viewport.last_layout_size
    } else {
        Vec2::new(1280.0, 800.0)
    }
}

fn summary_line(index: Option<&ProjectIndex>, progress: &PrepProgress) -> String {
    if let Some(idx) = index {
        let total_lines = idx.total_code_lines + idx.total_comment_lines + idx.total_blank_lines;
        format!(
            "{} files  {} lines  {} code  {}",
            fmt_u64_spaced(idx.total_files),
            fmt_u64_spaced(total_lines),
            fmt_u64_spaced(idx.total_code_lines),
            fmt_size_human(idx.total_bytes)
        )
    } else {
        format!(
            "{} files  {} lines  0 code  0 B",
            fmt_u64_spaced(progress.done()),
            fmt_u64_spaced(progress.lines())
        )
    }
}

fn draw_open_dialog(
    ctx: &egui::Context,
    panels: &mut UiPanelsState,
    ui_state: &mut HeaderUiState,
) -> Option<String> {
    let mut submit = false;
    let mut cancel = false;
    egui::Window::new("OPEN PROJECT")
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.label(
                RichText::new("Read-only active path selection")
                    .monospace()
                    .size(10.5)
                    .color(TEXT_MUTED),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let response = ui.add(
                    egui::TextEdit::singleline(&mut panels.new_path_input)
                        .desired_width(340.0)
                        .font(egui::TextStyle::Monospace),
                );
                if subtle_button(ui, "[ Open Path ]", false).clicked() {
                    submit = true;
                }
                if subtle_button(ui, "[ Cancel ]", false).clicked() {
                    cancel = true;
                }
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    submit = true;
                }
            });
        });
    if cancel || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.show_open_dialog = false;
        return None;
    }
    if submit {
        let trimmed = panels.new_path_input.trim().to_string();
        if !trimmed.is_empty() && std::path::Path::new(&trimmed).exists() {
            panels.active_path = trimmed.clone();
            ui_state.show_open_dialog = false;
            return Some(trimmed);
        }
    }
    None
}

pub fn draw_header(
    ctx: &egui::Context,
    index: Option<&ProjectIndex>,
    viewport: &mut ViewportState,
    panels: &mut UiPanelsState,
    compare: &mut CompareState,
    ui_state: &mut HeaderUiState,
    progress: &PrepProgress,
) -> Option<String> {
    let mut pending_scan: Option<String> = None;
    let frame = egui::Frame::NONE
        .fill(BG_BAR)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(Margin::symmetric(8, 3));
    egui::TopBottomPanel::top("top_header")
        .exact_height(50.0)
        .frame(frame)
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                ui.label(
                    RichText::new("NodeCode v1.4.0")
                        .monospace()
                        .size(12.0)
                        .strong()
                        .color(TEXT_ACTIVE),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(clip_path(&panels.active_path, 38))
                        .monospace()
                        .size(10.5)
                        .color(TEXT_MUTED),
                );
                ui.add_space(6.0);
                if subtle_button(ui, "[ Open ]", ui_state.show_open_dialog).clicked() {
                    ui_state.show_open_dialog = !ui_state.show_open_dialog;
                }
                if subtle_button(ui, "[ Re-index ]", false).clicked() {
                    pending_scan = Some(panels.active_path.clone());
                }
                if subtle_button(ui, "[ 2D ]", !viewport.is_3d).clicked() {
                    viewport.is_3d = false;
                    compare.set_3d(false);
                }
                if subtle_button(ui, "[ 3D ]", viewport.is_3d).clicked() {
                    viewport.is_3d = true;
                    compare.set_3d(true);
                }
                if subtle_button(ui, "[ Compare ]", compare.active).clicked() {
                    compare.toggle(&panels.active_path);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if subtle_button(ui, "[ Profiler ]", panels.show_profiler).clicked() {
                        panels.show_profiler = !panels.show_profiler;
                    }
                    if subtle_button(ui, "[ Details ]", panels.show_startup_details).clicked() {
                        panels.show_startup_details = !panels.show_startup_details;
                    }
                    if subtle_button(ui, "[ Area: Code | All ]", ui_state.area_all).clicked() {
                        ui_state.area_all = !ui_state.area_all;
                        viewport.last_layout_size = Vec2::ZERO;
                    }
                });
            });
            ui.add_space(1.0);
            ui.horizontal_centered(|ui| {
                if subtle_button(ui, "[ Overview ]", false).clicked() {
                    viewport.reset_view();
                    compare.reset();
                    viewport.focused_dir_idx = 0;
                    viewport.selected_node = None;
                    viewport.last_layout_size = Vec2::ZERO;
                }
                if subtle_button(ui, "[ Up ]", false).clicked() {
                    if let Some(idx) = index {
                        step_up_dir(viewport, idx.nodes_slice(), effective_view_size(viewport));
                    }
                }
                if subtle_button(ui, "[ Root ]", false).clicked() {
                    if let Some(idx) = index {
                        focus_dir(viewport, idx.nodes_slice(), 0, effective_view_size(viewport));
                    }
                }
                ui.add_space(4.0);
                ui.add(
                    egui::TextEdit::singleline(&mut viewport.search_query)
                        .hint_text("Filter...")
                        .desired_width(140.0)
                        .font(egui::TextStyle::Monospace),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(summary_line(index, progress))
                            .monospace()
                            .size(10.5)
                            .color(TEXT_MUTED),
                    );
                });
            });
        });
    if ui_state.show_open_dialog {
        if let Some(path) = draw_open_dialog(ctx, panels, ui_state) {
            pending_scan = Some(path);
        }
    }
    pending_scan
}
