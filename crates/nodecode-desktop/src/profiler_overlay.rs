use crate::canvas::ViewportState;
use crate::ffi::{fmt_ms_spaced, fmt_u64_spaced, ProjectIndex};
use crate::panels::UiPanelsState;
use crate::profiler::{core_loads, fmt_size_spaced, ProfilerState};
use crate::profiler_widgets::{
    draw_counters, draw_graph, draw_memory_section, draw_metric_bar, draw_per_core, BG_CARD,
    BORDER_OVERLAY, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::theme::subtle_button;
use egui::{Align2, Color32, RichText, ScrollArea};

const BG_OVERLAY: Color32 = Color32::from_rgb(0x10, 0x11, 0x14);

fn draw_contents(
    ui: &mut egui::Ui,
    state: &mut ProfilerState,
    index: &ProjectIndex,
    viewport: &ViewportState,
    cpu_ms: f64,
) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("PROFILER TELEMETRY").monospace().size(11.0).strong().color(TEXT_PRIMARY));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new("60 FPS TARGET").monospace().size(9.5).color(TEXT_SECONDARY));
        });
    });
    ui.add_space(6.0);
    egui::Frame::NONE
        .fill(BG_CARD)
        .stroke(egui::Stroke::new(1.0_f32, BORDER_OVERLAY))
        .inner_margin(egui::Margin::same(8))
        .corner_radius(1.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(format!("{:.0}", state.fps)).monospace().size(34.0).strong().color(TEXT_PRIMARY));
                    ui.label(RichText::new("FPS").monospace().size(9.5).color(TEXT_SECONDARY));
                });
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    let rows = [
                        ("Frame time", fmt_ms_spaced(state.frame_ms)),
                        ("1% low", format!("{:.1} FPS", state.low_1_fps)),
                        ("0.1% low", format!("{:.1} FPS", state.low_01_fps)),
                        ("Longest (60s)", fmt_ms_spaced(state.longest_ms)),
                    ];
                    for (label, value) in rows {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("{:<14}", label)).monospace().size(10.0).color(TEXT_SECONDARY));
                            ui.label(RichText::new(value).monospace().size(10.5).color(TEXT_PRIMARY));
                        });
                    }
                });
            });
            ui.add_space(6.0);
            draw_graph(ui, state);
        });
    ui.add_space(8.0);
    let cpu_bound = state.main_pct >= 45.0 || cpu_ms >= 8.0 || index.is_scanning_now();
    let banner = if cpu_bound { "CPU layout/UI bound" } else { "Idle / VSync limit" };
    egui::Frame::NONE
        .fill(BG_CARD)
        .stroke(egui::Stroke::new(1.0_f32, BORDER_OVERLAY))
        .inner_margin(egui::Margin::same(7))
        .corner_radius(1.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("BOTTLENECK").monospace().size(9.5).color(TEXT_SECONDARY));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(banner).monospace().size(11.0).color(TEXT_PRIMARY));
                });
            });
            ui.add_space(5.0);
            draw_metric_bar(ui, "Main Thread", state.main_pct);
            ui.add_space(4.0);
            draw_metric_bar(ui, "Scanner Workers", state.scanner_pct);
            ui.add_space(6.0);
            let count = fmt_u64_spaced(core_loads(state).len() as u64);
            let core_label = if state.show_per_core {
                format!("[ - ] PER-CORE CPU LOAD ({})", count)
            } else {
                format!("[ + ] PER-CORE CPU LOAD ({})", count)
            };
            if subtle_button(ui, &core_label, state.show_per_core).clicked() {
                state.show_per_core = !state.show_per_core;
            }
            if state.show_per_core {
                ui.add_space(4.0);
                draw_per_core(ui, state);
            }
        });
    ui.add_space(8.0);
    draw_memory_section(ui, state, index, viewport);
    ui.add_space(8.0);
    ui.separator();
    ui.label(RichText::new("LOADED OBJECTS").monospace().size(10.0).color(TEXT_PRIMARY));
    ui.add_space(4.0);
    draw_counters(ui, state, index, viewport);
}

pub fn draw_profiler_module(
    ui: &mut egui::Ui,
    index: &ProjectIndex,
    panel_state: &UiPanelsState,
    viewport: &ViewportState,
    profiler: &ProfilerState,
) {
    ui.add_space(8.0);
    ui.separator();
    ui.label(
        RichText::new("PROFILER MODULE")
            .monospace()
            .strong()
            .color(TEXT_PRIMARY),
    );
    ui.add_space(4.0);
    egui::Frame::new()
        .fill(Color32::from_rgb(0x10, 0x11, 0x14))
        .stroke(egui::Stroke::new(1.0_f32, BORDER_OVERLAY))
        .inner_margin(6.0)
        .corner_radius(1.0)
        .show(ui, |ui| {
            let rows: [(&str, String); 8] = [
                ("Loaded Nodes", fmt_u64_spaced(index.node_count as u64)),
                ("Visible Elements", fmt_u64_spaced(viewport.visible_elements as u64)),
                (
                    "Glyph Quads / Lines",
                    format!(
                        "{} / {}",
                        fmt_u64_spaced(viewport.glyph_quads as u64),
                        fmt_u64_spaced(viewport.text_lines as u64)
                    ),
                ),
                (
                    "Cached Buffers",
                    fmt_u64_spaced(viewport.source_cache.len() as u64),
                ),
                (
                    "GPU Textures / Atlases",
                    format!(
                        "{} / {}",
                        fmt_u64_spaced(profiler.gpu_textures as u64),
                        fmt_u64_spaced(profiler.glyph_atlases as u64)
                    ),
                ),
                ("Process RSS", fmt_size_spaced(profiler.rss_bytes)),
                ("CPU Frame Time", fmt_ms_spaced(panel_state.cpu_frame_ms)),
                ("Render Rate", format!("{:.0} FPS", profiler.fps)),
            ];
            egui::Grid::new("right_profiler_grid")
                .num_columns(2)
                .spacing([8.0, 2.0])
                .show(ui, |ui| {
                    for (label, value) in rows {
                        ui.label(RichText::new(label).monospace().size(10.0).color(TEXT_SECONDARY));
                        ui.label(RichText::new(value).monospace().size(10.0).color(TEXT_PRIMARY));
                        ui.end_row();
                    }
                });
        });
}

pub fn draw_profiler_overlay(
    ctx: &egui::Context,
    state: &mut ProfilerState,
    index: &ProjectIndex,
    viewport: &ViewportState,
    cpu_ms: f64,
) {
    let tex = ctx.tex_manager();
    let guard = tex.read();
    let mut atlases = 0usize;
    for (_, tile_meta) in guard.allocated() {
        let name = tile_meta.name.to_ascii_lowercase();
        if name.contains("font") || name.contains("atlas") {
            atlases += 1;
        }
    }
    state.gpu_textures = guard.num_allocated();
    state.glyph_atlases = atlases;
    let max_h = (ctx.screen_rect().height() - 84.0).max(240.0);
    egui::Area::new(egui::Id::new("profiler_overlay"))
        .anchor(Align2::RIGHT_TOP, [-8.0, 34.0])
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(BG_OVERLAY)
                .stroke(egui::Stroke::new(1.0_f32, BORDER_OVERLAY))
                .inner_margin(egui::Margin::same(10))
                .corner_radius(1.0)
                .show(ui, |ui| {
                    ui.set_width(372.0);
                    ScrollArea::vertical()
                        .id_salt("profiler_overlay_scroll")
                        .max_height(max_h)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            draw_contents(ui, state, index, viewport, cpu_ms);
                        });
                });
        });
}
