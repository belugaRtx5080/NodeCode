mod actions;
mod camera3d;
mod blocks3d;
mod breadcrumbs;
mod canvas;
mod codegrid;
mod codegrid3d;
mod colormode;
mod compare;
mod compare_sidebar;
mod compare_view;
mod ffi;
mod glyph_atlas;
mod glyph_render;
mod gpu_canvas;
mod gpu_tiles;
mod gpu_util;
mod gpu_shaders;
mod hatch;
mod graphics;
mod header;
mod inspector;
mod inspector_data;
mod lod;
mod navigation;
mod palette;
mod panels;
mod prep_overlay;
mod profiler;
mod profiler_overlay;
mod profiler_widgets;
mod render2d;
mod render2d_gpu;
mod render3d;
mod source;
mod theme;
mod tiles;
mod viewport_input;

use canvas::{
    draw_code_canvas, draw_preparing_canvas, world_dims_for_viewport, ViewportState,
};
use eframe::egui;
use egui::{RichText, Stroke, Vec2};
use ffi::{fmt_ms_spaced, fmt_u64_spaced, now_ms, ProjectIndex};
use header::HeaderUiState;
use panels::{draw_left_file_navigator, draw_right_metrics_panel, UiPanelsState};
use prep_overlay::PrepProgress;
use profiler::ProfilerState;
use std::os::raw::c_void;
use std::sync::{Arc, Mutex};
use theme::{
    apply_low_profile_theme, BG_PANEL, BG_VIEWPORT, BORDER, TEXT_ACTIVE, TEXT_MUTED,
};

struct NodeCodeApp {
    index: Arc<Mutex<Box<ProjectIndex>>>,
    viewport: ViewportState,
    panels: UiPanelsState,
    profiler: ProfilerState,
    compare: compare::CompareState,
    header: HeaderUiState,
    progress: Arc<PrepProgress>,
    window_init_ms: f64,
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
            header: HeaderUiState::default(),
            progress: Arc::new(PrepProgress::default()),
            window_init_ms,
        };
        let gpu_ready = match cc.wgpu_render_state.as_ref() {
            Some(rs) => {
                let info = rs.adapter.get_info();
                app.panels.gpu_info = format!("WGPU | {} | {}", info.vendor, info.name);
                gpu_canvas::install(rs)
            }
            None => {
                app.panels.gpu_info = graphics::detect_gpu(cc.gl.as_ref());
                false
            }
        };
        app.viewport.gpu_enabled = gpu_ready;
        app.trigger_scan(initial_path);
        app
    }
    fn trigger_scan(&mut self, path: String) {
        self.panels.active_path = path.clone();
        self.panels.new_path_input = path.clone();
        self.viewport.source_cache.clear();
        self.viewport.reset_view();
        self.viewport.last_layout_size = Vec2::ZERO;
        self.viewport.focused_dir_idx = 0;
        self.viewport.selected_node = None;
        self.viewport.scroll_tree_to_selected = false;
        self.progress.start_walk();
        let idx_clone = Arc::clone(&self.index);
        let progress = Arc::clone(&self.progress);
        let init_ms = self.window_init_ms;
        let area_all = self.header.area_all;
        let layout_dims = world_dims_for_viewport(self.viewport.last_layout_size);
        std::thread::spawn(move || {
            let user = Arc::as_ptr(&progress) as *mut c_void;
            if let Ok(mut guard) = idx_clone.lock() {
                guard.scan_with_progress(
                    &path,
                    Some(prep_overlay::progress_callback),
                    user,
                );
                guard.telemetry.init_ms = init_ms;
                guard.telemetry.total_ms += init_ms;
                let total_lines =
                    guard.total_code_lines + guard.total_comment_lines + guard.total_blank_lines;
                progress.start_layout(guard.node_count as u64, total_lines);
                guard.compute_layout_with_progress(
                    layout_dims.x,
                    layout_dims.y,
                    area_all,
                    Some(prep_overlay::progress_callback),
                    user,
                );
            }
            progress.finish();
        });
    }
}
impl eframe::App for NodeCodeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let frame_t0 = unsafe { now_ms() };
        let mut pending_scan: Option<String> = None;
        let index_arc = Arc::clone(&self.index);
        let mut guard_opt = index_arc.try_lock().ok();
        let idx_ref: Option<&ProjectIndex> = guard_opt.as_deref().map(|b| b.as_ref());
        if let Some(path) = header::draw_header(
            ctx,
            idx_ref,
            &mut self.viewport,
            &mut self.panels,
            &mut self.compare,
            &mut self.header,
            &self.progress,
        ) {
            pending_scan = Some(path);
        }
        let panel_frame = egui::Frame::NONE
            .fill(BG_PANEL)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .inner_margin(egui::Margin::symmetric(8, 6));
        if let Some(boxed) = guard_opt.as_deref() {
            let idx = boxed.as_ref();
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
                        compare_sidebar::draw_compare_sidebar(ui, &mut self.compare, &self.panels.active_path);
                    } else {
                        draw_left_file_navigator(ui, idx, &mut self.panels, &mut self.viewport);
                    }
                });
            if !self.compare.active {
                egui::SidePanel::right("right_metrics_panel")
                    .default_width(300.0)
                    .min_width(220.0)
                    .max_width(400.0)
                    .resizable(true)
                    .frame(panel_frame)
                    .show(ctx, |ui| {
                        draw_right_metrics_panel(
                            ui,
                            idx,
                            &mut self.panels,
                            &self.viewport,
                            &self.profiler,
                        );
                    });
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(BG_VIEWPORT))
            .show(ctx, |ui| {
                if let Some(boxed) = guard_opt.as_deref_mut() {
                    let idx = boxed.as_mut();
                    if self.compare.active {
                        compare_view::draw_compare_center(ui, &mut self.compare);
                        return;
                    }
                    breadcrumbs::handle_breadcrumb_keys(ui, idx.nodes_slice(), &mut self.viewport);
                    let avail = ui.available_size();
                    self.viewport.last_layout_size = avail;
                    if idx.node_count > 0 {
                        let target = world_dims_for_viewport(avail);
                        let mismatch = idx.nodes_slice().first().map_or(false, |root| {
                            (root.w - target.x).abs() > 0.5 || (root.h - target.y).abs() > 0.5
                        });
                        if self.viewport.layout_dirty || (!self.viewport.world_fitted && mismatch) {
                            idx.compute_layout_area(target.x, target.y, self.header.area_all);
                            self.viewport.layout_dirty = false;
                            self.viewport.world_fitted = false;
                        }
                    }
                    draw_code_canvas(ui, idx, &mut self.viewport);
                } else {
                    draw_preparing_canvas(ui, &mut self.viewport, &self.progress);
                }
            });

        if self.panels.show_startup_details {
            if let Some(boxed) = guard_opt.as_deref() {
                let idx = boxed.as_ref();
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
                            format!(
                                "Skipped Sources   : {} binary | {} oversized | {} links",
                                fmt_u64_spaced(idx.skipped_binary),
                                fmt_u64_spaced(idx.skipped_oversized),
                                fmt_u64_spaced(idx.symlink_count)
                            ),
                        ];
                        for line in rows {
                            ui.label(RichText::new(line).monospace().size(11.0).color(TEXT_MUTED));
                        }
                        ui.separator();
                        ui.label(
                            RichText::new(format!("Total Ready Time  : {}", fmt_ms_spaced(t.total_ms)))
                                .monospace()
                                .size(11.0)
                                .strong()
                                .color(TEXT_ACTIVE),
                        );
                    });
            }
        }
        if self.panels.show_profiler {
            if let Some(boxed) = guard_opt.as_deref() {
                profiler::draw_profiler_overlay(
                    ctx,
                    &mut self.profiler,
                    boxed.as_ref(),
                    &self.viewport,
                    self.panels.cpu_frame_ms,
                );
            }
        }
        if self.progress.is_active() {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
        drop(guard_opt);
        if let Some(path) = pending_scan {
            if !self.progress.is_active() {
                self.trigger_scan(path);
            }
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
            .with_title("NodeCode v3.0.0")
            .with_inner_size([1440.0, 900.0]),
        ..Default::default()
    };
    eframe::run_native(
        "NodeCode",
        options,
        Box::new(move |cc| Ok(Box::new(NodeCodeApp::new(cc, start_ms)))),
    )
}
