use crate::canvas::ViewportState;
use crate::ffi::FileNode;
use crate::navigation::{breadcrumb_chain, focus_dir, step_up_dir};
use crate::theme::{subtle_button, BG_BAR, BORDER, TEXT_DIM};
use egui::{Margin, RichText, Stroke, Ui};

pub fn draw_breadcrumbs(ui: &mut Ui, nodes: &[FileNode], state: &mut ViewportState) {
    if nodes.is_empty() {
        return;
    }
    let viewport_size = if state.last_layout_size.x > 16.0 && state.last_layout_size.y > 16.0 {
        state.last_layout_size
    } else {
        ui.available_size()
    };
    if !ui.ctx().wants_keyboard_input() && ui.input(|i| i.key_pressed(egui::Key::Backspace)) {
        step_up_dir(state, nodes, viewport_size);
    }
    egui::Frame::NONE
        .fill(BG_BAR)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                if subtle_button(ui, "[ .. ]", false).clicked() {
                    step_up_dir(state, nodes, viewport_size);
                }
                let chain = breadcrumb_chain(nodes, state.focused_dir_idx);
                for (pos, idx) in chain.iter().enumerate() {
                    if pos > 0 {
                        ui.label(
                            RichText::new(">")
                                .monospace()
                                .size(11.0)
                                .color(TEXT_DIM),
                        );
                    }
                    let label = if *idx == 0 {
                        "root".to_string()
                    } else {
                        nodes[*idx].name_str()
                    };
                    if subtle_button(ui, &label, *idx == state.focused_dir_idx).clicked() {
                        focus_dir(state, nodes, *idx, viewport_size);
                    }
                }
            });
        });
}
