use crate::canvas::ViewportState;
use crate::colormode::ColorMode;
use crate::ffi::FileNode;
use crate::navigation::step_up_dir;
use egui::Ui;

pub fn handle_breadcrumb_keys(ui: &Ui, nodes: &[FileNode], state: &mut ViewportState) {
    if nodes.is_empty() {
        return;
    }
    if ui.ctx().wants_keyboard_input() {
        return;
    }
    if ui.input(|i| i.key_pressed(egui::Key::Backspace)) {
        let viewport_size = if state.last_layout_size.x > 16.0 && state.last_layout_size.y > 16.0 {
            state.last_layout_size
        } else {
            ui.available_size()
        };
        step_up_dir(state, nodes, viewport_size);
    }
    if ui.input(|i| i.key_pressed(egui::Key::C)) {
        let current = state.color_mode;
        let pos = ColorMode::ALL.iter().position(|m| *m == current).unwrap_or(0);
        state.color_mode = ColorMode::ALL[(pos + 1) % ColorMode::ALL.len()];
    }
}
