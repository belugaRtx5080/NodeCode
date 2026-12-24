mod actions;
mod camera3d;
mod blocks3d;
mod breadcrumbs;
mod canvas;
mod colormode;
mod codegrid;
mod compare;
mod compare_view;
mod ffi;
mod lod;
mod navigation;
mod palette;
mod panels;
mod profiler;
mod profiler_overlay;
mod profiler_widgets;
mod render2d;
mod render3d;
mod source;
mod theme;
mod tiles;

use canvas::{draw_code_canvas, ViewportState};
use colormode::ColorMode;
use eframe::egui;
use egui::{RichText, Stroke, Vec2};
use ffi::{fmt_mb_spaced, fmt_ms_spaced, fmt_u64_spaced, now_ms, ProjectIndex};
use panels::{draw_left_file_navigator, draw_right_metrics_panel, UiPanelsState};
use profiler::ProfilerState;
use std::sync::{Arc, Mutex};
use theme::{
    apply_low_profile_theme, subtle_button, BG_BAR, BG_PANEL, BG_VIEWPORT, BORDER, TEXT_ACTIVE,
    TEXT_DIM, TEXT_MUTED,
};

struct NodeCodeApp {
    index: Arc<Mutex<Box<ProjectIndex>>>,
    viewport: ViewportState,
    panels: UiPanelsState,
    profiler: ProfilerState,
    compare: compare::CompareState,
    window_init_ms: f64,
    scan_started_ms: f64,
}

impl NodeCodeApp {
    fn new(cc: &eframe::CreationContext<'_>, start_ms: f64) -> Self {
        apply_low_profile_theme(&cc.egui_ctx);
        let initial_path = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
        let index = Arc::new(Mutex::new(ProjectIndex::new_boxed()));
        let window_init_ms = unsafe { now_ms() } - start_ms;
        let mut app = Self {
            index,
            viewport: ViewportState::default(),
            panels: UiPanelsState::default(),
            profiler: ProfilerState::new(),
            compare: compare::CompareState::default(),
            window_init_ms,
            scan_started_ms: 0.0,
        };
        app.trigger_scan(initial_path);
        app
    }

    fn trigger_scan(&mut self, path: String) {
        self.scan_started_ms = unsafe { now_ms() };
        self.panels.active_path = path.clone();
        self.panels.new_path_input = path.clone();
        self.viewport.file_cache.clear();
        self.viewport.reset_view();
        self.viewport.last_layout_size = Vec2::ZERO;
        self.viewport.focused_dir_idx = 0;
        self.viewport.selected_node = None;
        self.viewport.scroll_tree_to_selected = false;
        let idx_clone = Arc::clone(&self.index);
        let init_ms = self.window_init_ms;
        std::thread::spawn(move || {
            if let Ok(mut guard) = idx_clone.lock() {
                guard.scan(&path);
                guard.telemetry.init_ms = init_ms;
                guard.telemetry.total_ms += init_ms;
                guard.compute_layout(1280.0, 800.0);
            }
        });
    }
}

impl eframe::App for NodeCodeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let frame_t0 = unsafe { now_ms() };
        let mut pending_scan: Option<String> = None;
        if let Ok(mut idx) = self.index.try_lock() {
            egui::TopBottomPanel::top("top_bar")
                .exact_height(26.0)
                .frame(
                    egui::Frame::NONE
                        .fill(BG_BAR)
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .inner_margin(egui::Margin::symmetric(8, 2)),
                )
                .show(ctx, |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.label(RichText::new("NODECODE v1.1.0").monospace().size(11.0).color(TEXT_MUTED));
                        if subtle_button(ui, "[ 2D ]", !self.viewport.is_3d).clicked() { self.viewport.is_3d = false; self.compare.set_3d(false); }
                        if subtle_button(ui, "[ 3D ]", self.viewport.is_3d).clicked() { self.viewport.is_3d = true; self.compare.set_3d(true); }
                        if subtle_button(ui, "[ Reset ]", false).clicked() { self.viewport.reset_view(); self.compare.reset(); }
                        for mode in ColorMode::ALL {
                            let label = format!("[ {} ]", mode.label());
                            if subtle_button(ui, &label, self.viewport.color_mode == mode).clicked() {
                                self.viewport.color_mode = mode;
                            }
                        }
                        if subtle_button(ui, "[ Compare ]", self.compare.active).clicked() {
                            self.compare.toggle(&self.panels.active_path);
                        }
                        ui.add(egui::TextEdit::singleline(&mut self.viewport.search_query)
                            .hint_text("Filter...").desired_width(120.0).font(egui::TextStyle::Monospace));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if subtle_button(ui, "[ Profiler ]", self.panels.show_profiler).clicked() {
                                self.panels.show_profiler = !self.panels.show_profiler;
                            }
                            if subtle_button(ui, "[ Startup ]", self.panels.show_startup_details).clicked() {
                                self.panels.show_startup_details = !self.panels.show_startup_details;
                            }
                        });
                    });
                });

            egui::TopBottomPanel::bottom("bottom_status_bar")
                .exact_height(22.0)
                .frame(
                    egui::Frame::NONE
                        .fill(BG_BAR)
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .inner_margin(egui::Margin::symmetric(8, 2)),
                )
                .show(ctx, |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.label(RichText::new(&self.panels.active_path).monospace().size(10.5).color(TEXT_DIM));
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                if idx.is_scanning_now() {
                                    let elapsed = unsafe { now_ms() } - self.scan_started_ms;
                                    let status = format!(
                                        "Indexing: {} files | {} lines | {}",
                                        fmt_u64_spaced(idx.live_files()),
                                        fmt_u64_spaced(idx.live_lines()),
                                        fmt_ms_spaced(elapsed)
                                    );
                                    ui.label(RichText::new(status).monospace().size(10.5).color(TEXT_ACTIVE));
                                    ctx.request_repaint();
                                } else {
                                    let summary = format!(
                                        "{} files  |  {} code  |  {}  |  zoom {:.1}x",
                                        fmt_u64_spaced(idx.total_files),
                                        fmt_u64_spaced(idx.total_code_lines),
                                        fmt_mb_spaced(idx.total_bytes),
                                        self.viewport.zoom
                                    );
                                    ui.label(RichText::new(summary).monospace().size(10.5).color(TEXT_MUTED));
                                }
                            },
                        );
                    });
                });

            if self.panels.show_startup_details {
                egui::Window::new("STARTUP TELEMETRY")
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        let t = idx.telemetry;
                        let rows = [
                            format!("Window / GPU Init : {}", fmt_ms_spaced(t.init_ms)),
                            format!("Filesystem Walk   : {}", fmt_ms_spaced(t.walk_fs_ms)),
                            format!("Line & AST Parse  : {}", fmt_ms_spaced(t.parse_lines_ms)),
                            format!("2D/3D Layout      : {}", fmt_ms_spaced(t.layout_ms)),
                        ];
                        for line in rows {
                            ui.label(RichText::new(line).monospace().size(11.0).color(TEXT_MUTED));
                        }
                        ui.separator();
                        ui.label(RichText::new(format!("Total Ready Time  : {}", fmt_ms_spaced(t.total_ms)))
                            .monospace().size(11.0).strong().color(TEXT_ACTIVE));
                    });
            }

            let panel_frame = egui::Frame::NONE
                .fill(BG_PANEL)
                .stroke(Stroke::new(1.0_f32, BORDER))
                .inner_margin(egui::Margin::symmetric(8, 6));
            let left_w = if self.compare.active { 360.0 } else { 230.0 };
            let left_max = if self.compare.active { 520.0 } else { 360.0 };
            egui::SidePanel::left("left_file_navigator")
                .default_width(left_w)
                .min_width(180.0)
                .max_width(left_max)
                .resizable(true)
                .frame(panel_frame)
                .show(ctx, |ui| {
                    if self.compare.active {
                        compare::draw_compare_sidebar(ui, &mut self.compare, &self.panels.active_path);
                    } else {
                        draw_left_file_navigator(ui, &idx, &mut self.panels, &mut self.viewport, &mut pending_scan);
                    }
                });
            if !self.compare.active {
                egui::SidePanel::right("right_metrics_panel")
                    .default_width(260.0)
                    .min_width(220.0)
                    .max_width(400.0)
                    .resizable(true)
                    .frame(panel_frame)
                    .show(ctx, |ui| {
                        draw_right_metrics_panel(ui, &idx, &mut self.panels, &self.viewport, &self.profiler);
                    });
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(BG_VIEWPORT))
                .show(ctx, |ui| {
                    if self.compare.active {
                        compare_view::draw_compare_center(ui, &mut self.compare);
                        return;
                    }
                    breadcrumbs::draw_breadcrumbs(ui, idx.nodes_slice(), &mut self.viewport);
                    let avail = ui.available_size();
                    if idx.node_count > 0 && avail.x > 16.0 && avail.y > 16.0 {
                        if (avail - self.viewport.last_layout_size).length() > 4.0 {
                            idx.compute_layout(avail.x, avail.y);
                            self.viewport.last_layout_size = avail;
                            let focused = self.viewport.focused_dir_idx;
                            if focused > 0 {
                                if let Some(node) = idx.nodes_slice().get(focused) {
                                    self.viewport.focus_node(node, avail);
                                }
                            }
                        }
                    }
                    let langs_copy = idx.langs;
                    let lang_count = idx.lang_count;
                    draw_code_canvas(ui, idx.nodes_slice(), &langs_copy[..lang_count], &mut self.viewport);
                });
            if self.panels.show_profiler {
                profiler::draw_profiler_overlay(ctx, &mut self.profiler, &idx, &self.viewport, self.panels.cpu_frame_ms);
            }
        } else {
            ctx.request_repaint();
        }
        if let Some(path) = pending_scan {
            self.trigger_scan(path);
        }
        let end_ms = unsafe { now_ms() };
        self.panels.cpu_frame_ms = end_ms - frame_t0;
        self.profiler.record_frame(end_ms, self.panels.cpu_frame_ms);
        if self.panels.show_profiler {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
    }
}
fn main() -> eframe::Result<()> {
    let start_ms = unsafe { now_ms() };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("NodeCode v1.1.0")
            .with_inner_size([1440.0, 900.0]),
        ..Default::default()
    };
    eframe::run_native(
        "NodeCode",
        options,
        Box::new(move |cc| Ok(Box::new(NodeCodeApp::new(cc, start_ms)))),
    )
}
