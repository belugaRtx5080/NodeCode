mod camera3d;
mod blocks3d;
mod canvas;
mod ffi;
mod lod;
mod palette;
mod panels;
mod render3d;
mod theme;
mod tiles;

use canvas::{draw_code_canvas, ViewportState};
use eframe::egui;
use egui::{RichText, Stroke};
use ffi::{fmt_mb_spaced, fmt_ms_spaced, fmt_u64_spaced, now_ms, ProjectIndex};
use panels::{draw_left_project_manager, draw_right_metrics_panel, ProjectEntry, UiPanelsState};
use std::sync::{Arc, Mutex};
use theme::{
    apply_low_profile_theme, subtle_button, BG_BAR, BG_PANEL, BG_VIEWPORT, BORDER, TEXT_ACTIVE,
    TEXT_DIM, TEXT_MUTED,
};

struct NodeCodeApp {
    index: Arc<Mutex<Box<ProjectIndex>>>,
    viewport: ViewportState,
    panels: UiPanelsState,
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
            window_init_ms,
            scan_started_ms: 0.0,
        };
        app.trigger_scan(initial_path);
        app
    }

    fn trigger_scan(&mut self, path: String) {
        self.scan_started_ms = unsafe { now_ms() };
        self.viewport.file_cache.clear();
        self.viewport.reset_view();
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
            egui::TopBottomPanel::top("top_tab_bar")
                .exact_height(26.0)
                .frame(
                    egui::Frame::NONE
                        .fill(BG_BAR)
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .inner_margin(egui::Margin::symmetric(8, 2)),
                )
                .show(ctx, |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.label(
                            RichText::new("NODECODE v0.5.0")
                                .monospace()
                                .size(11.0)
                                .color(TEXT_MUTED),
                        );
                        ui.separator();
                        for i in 0..self.panels.projects.len() {
                            let active = i == self.panels.active_project_idx;
                            let name = self.panels.projects[i].name.clone();
                            if subtle_button(ui, &name, active).clicked() {
                                self.panels.active_project_idx = i;
                                pending_scan = Some(self.panels.projects[i].path.clone());
                            }
                        }
                        ui.separator();
                        if subtle_button(ui, "2D", !self.viewport.is_3d).clicked() {
                            self.viewport.is_3d = false;
                        }
                        if subtle_button(ui, "3D", self.viewport.is_3d).clicked() {
                            self.viewport.is_3d = true;
                        }
                        if subtle_button(ui, "Reset", false).clicked() {
                            self.viewport.reset_view();
                        }
                        ui.separator();
                        ui.add(
                            egui::TextEdit::singleline(&mut self.viewport.search_query)
                                .hint_text("Filter files...")
                                .desired_width(130.0)
                                .font(egui::TextStyle::Monospace),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if subtle_button(ui, "Profiler", self.panels.show_profiler).clicked() {
                                self.panels.show_profiler = !self.panels.show_profiler;
                            }
                            if !idx.is_scanning_now() {
                                let st = format!("Startup {}", fmt_ms_spaced(idx.telemetry.total_ms));
                                if subtle_button(ui, &st, self.panels.show_startup_details)
                                    .clicked()
                                {
                                    self.panels.show_startup_details =
                                        !self.panels.show_startup_details;
                                }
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
                        let active_path = self
                            .panels
                            .projects
                            .get(self.panels.active_project_idx)
                            .map(|p| p.path.as_str())
                            .unwrap_or(".");
                        ui.label(
                            RichText::new(active_path)
                                .monospace()
                                .size(10.5)
                                .color(TEXT_DIM),
                        );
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
                                    ui.label(
                                        RichText::new(status)
                                            .monospace()
                                            .size(10.5)
                                            .color(TEXT_ACTIVE),
                                    );
                                    ctx.request_repaint();
                                } else {
                                    let summary = format!(
                                        "{} files  |  {} code  |  {}  |  zoom {:.1}x",
                                        fmt_u64_spaced(idx.total_files),
                                        fmt_u64_spaced(idx.total_code_lines),
                                        fmt_mb_spaced(idx.total_bytes),
                                        self.viewport.zoom
                                    );
                                    ui.label(
                                        RichText::new(summary)
                                            .monospace()
                                            .size(10.5)
                                            .color(TEXT_MUTED),
                                    );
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
                            ui.label(
                                RichText::new(line)
                                    .monospace()
                                    .size(11.0)
                                    .color(TEXT_MUTED),
                            );
                        }
                        ui.separator();
                        ui.label(
                            RichText::new(format!(
                                "Total Ready Time  : {}",
                                fmt_ms_spaced(t.total_ms)
                            ))
                            .monospace()
                            .size(11.0)
                            .strong()
                            .color(TEXT_ACTIVE),
                        );
                    });
            }

            let panel_frame = egui::Frame::NONE
                .fill(BG_PANEL)
                .stroke(Stroke::new(1.0_f32, BORDER))
                .inner_margin(egui::Margin::symmetric(8, 6));
            egui::SidePanel::left("left_projects_panel")
                .default_width(210.0)
                .resizable(true)
                .frame(panel_frame)
                .show(ctx, |ui| {
                    draw_left_project_manager(
                        ui,
                        &idx,
                        &mut self.panels,
                        &mut self.viewport,
                        &mut pending_scan,
                    );
                });
            egui::SidePanel::right("right_metrics_panel")
                .default_width(245.0)
                .resizable(true)
                .frame(panel_frame)
                .show(ctx, |ui| {
                    draw_right_metrics_panel(ui, &idx, &mut self.panels, &self.viewport);
                });
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(BG_VIEWPORT))
                .show(ctx, |ui| {
                    let avail = ui.available_size();
                    if (avail - self.viewport.last_layout_size).length() > 4.0
                        && idx.node_count > 0
                    {
                        idx.compute_layout(avail.x, avail.y);
                        self.viewport.last_layout_size = avail;
                    }
                    let langs_copy = idx.langs;
                    let lang_count = idx.lang_count;
                    draw_code_canvas(
                        ui,
                        idx.nodes_slice(),
                        &langs_copy[..lang_count],
                        &mut self.viewport,
                    );
                });
        } else {
            ctx.request_repaint();
        }
        if let Some(path) = pending_scan {
            if !self.panels.projects.iter().any(|p| p.path == path) {
                let name = std::path::Path::new(&path)
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.clone());
                self.panels.projects.push(ProjectEntry {
                    name,
                    path: path.clone(),
                });
                self.panels.active_project_idx = self.panels.projects.len() - 1;
            }
            self.trigger_scan(path);
        }
        self.panels.cpu_frame_ms = unsafe { now_ms() } - frame_t0;
    }
}
fn main() -> eframe::Result<()> {
    let start_ms = unsafe { now_ms() };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("NodeCode v0.5.0")
            .with_inner_size([1440.0, 900.0]),
        ..Default::default()
    };
    eframe::run_native(
        "NodeCode",
        options,
        Box::new(move |cc| Ok(Box::new(NodeCodeApp::new(cc, start_ms)))),
    )
}
