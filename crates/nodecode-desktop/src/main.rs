mod canvas;
mod ffi;
mod panels;
use canvas::{draw_code_canvas, ViewportState};
use eframe::egui;
use egui::{Color32, CornerRadius, RichText, Stroke, Vec2};
use ffi::{fmt_ms_spaced, fmt_u64_spaced, now_ms, ProjectIndex};
use panels::{draw_left_project_manager, draw_right_metrics_panel, UiPanelsState};
use std::sync::{Arc, Mutex};
struct NodeCodeApp {
index: Arc<Mutex<Box<ProjectIndex>>>,
viewport: ViewportState,
panels: UiPanelsState,
window_init_ms: f64,
scan_started_ms: f64,
}
impl NodeCodeApp {
fn new(cc: &eframe::CreationContext<'_>, start_ms: f64) -> Self {
apply_industrial_theme(&cc.egui_ctx);
let initial_path = std::env::args()
.nth(1)
.unwrap_or_else(|| ".".to_string());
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
fn apply_industrial_theme(ctx: &egui::Context) {
let mut style = (*ctx.style()).clone();
style.visuals.dark_mode = true;
style.visuals.window_fill = Color32::from_rgb(0x1C, 0x1D, 0x34);
style.visuals.panel_fill = Color32::from_rgb(0x1C, 0x1D, 0x34);
style.visuals.extreme_bg_color = Color32::from_rgb(0x13, 0x14, 0x28);
style.visuals.faint_bg_color = Color32::from_rgb(0x18, 0x19, 0x30);
let sharp = CornerRadius::same(1);
style.visuals.window_corner_radius = sharp;
style.visuals.menu_corner_radius = sharp;
style.visuals.widgets.noninteractive.corner_radius = sharp;
style.visuals.widgets.inactive.corner_radius = sharp;
style.visuals.widgets.hovered.corner_radius = sharp;
style.visuals.widgets.active.corner_radius = sharp;
style.visuals.widgets.open.corner_radius = sharp;
style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(0x22, 0x24, 0x40);
style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x2E, 0x32, 0x56);
style.visuals.widgets.active.bg_fill = Color32::from_rgb(0x3B, 0x42, 0x68);
style.visuals.selection.bg_fill = Color32::from_rgb(0x3B, 0x42, 0x68);
style.visuals.window_stroke = Stroke::new(1.0, Color32::from_rgb(0x28, 0x2A, 0x46));
style.visuals.widgets.noninteractive.bg_stroke =
Stroke::new(1.0, Color32::from_rgb(0x28, 0x2A, 0x46));
style.visuals.window_shadow = egui::Shadow::NONE;
style.visuals.popup_shadow = egui::Shadow::NONE;
ctx.set_style(style);
}
impl eframe::App for NodeCodeApp {
fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
let frame_t0 = unsafe { now_ms() };
let mut pending_scan: Option<String> = None;
if let Ok(mut idx) = self.index.try_lock() {
egui::TopBottomPanel::top("telemetry_bar")
.exact_height(28.0)
.show(ctx, |ui| {
ui.horizontal_centered(|ui| {
ui.label(
RichText::new("NODECODE v0.1.0")
.monospace()
.strong()
.color(Color32::from_rgb(0xE6, 0xE8, 0xF0)),
);
ui.separator();
if ui.selectable_label(!self.viewport.is_3d, "[ 2D PLAN ]").clicked() {
self.viewport.is_3d = false;
}
if ui.selectable_label(self.viewport.is_3d, "[ 3D LAYERS ]").clicked() {
self.viewport.is_3d = true;
}
if ui.button("[ RESET VIEW ]").clicked() {
self.viewport.zoom = 1.0;
self.viewport.pan = Vec2::ZERO;
}
ui.separator();
if idx.is_scanning_now() {
let elapsed = unsafe { now_ms() } - self.scan_started_ms;
let live_text = format!(
"INDEXING: {} files | {} lines | {}",
fmt_u64_spaced(idx.live_files()),
fmt_u64_spaced(idx.live_lines()),
fmt_ms_spaced(elapsed)
);
ui.label(
RichText::new(live_text)
.monospace()
.color(Color32::from_rgb(0xE6, 0xE8, 0xF0)),
);
ctx.request_repaint();
} else {
let startup_label = format!(
"[ STARTUP: {} ]",
fmt_ms_spaced(idx.telemetry.total_ms)
);
if ui.button(RichText::new(startup_label).monospace()).clicked() {
self.panels.show_startup_details = !self.panels.show_startup_details;
}
}
ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
let prof_label = if self.panels.show_profiler {
"[ PROFILER: ON ]"
} else {
"[ PROFILER: OFF ]"
};
if ui.button(RichText::new(prof_label).monospace()).clicked() {
self.panels.show_profiler = !self.panels.show_profiler;
}
});
});
});
if self.panels.show_startup_details {
egui::Window::new("STARTUP TELEMETRY BREAKDOWN")
.collapsible(false)
.resizable(false)
.show(ctx, |ui| {
let t = idx.telemetry;
ui.label(
RichText::new(format!("Window / GPU Init : {}", fmt_ms_spaced(t.init_ms)))
.monospace(),
);
ui.label(
RichText::new(format!("Filesystem Walk   : {}", fmt_ms_spaced(t.walk_fs_ms)))
.monospace(),
);
ui.label(
RichText::new(format!(
"Line & AST Parse  : {}",
fmt_ms_spaced(t.parse_lines_ms)
))
.monospace(),
);
ui.label(
RichText::new(format!("2D/3D Layout      : {}", fmt_ms_spaced(t.layout_ms)))
.monospace(),
);
ui.separator();
ui.label(
RichText::new(format!("Total Ready Time  : {}", fmt_ms_spaced(t.total_ms)))
.monospace()
.strong(),
);
});
}
egui::SidePanel::left("left_projects_panel")
.default_width(240.0)
.resizable(true)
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
.default_width(270.0)
.resizable(true)
.show(ctx, |ui| {
draw_right_metrics_panel(ui, &idx, &mut self.panels, &self.viewport);
});
egui::CentralPanel::default()
.frame(egui::Frame::NONE.fill(Color32::from_rgb(0x13, 0x14, 0x28)))
.show(ctx, |ui| {
let avail = ui.available_size();
if (avail - self.viewport.last_layout_size).length() > 4.0 && idx.node_count > 0 {
idx.compute_layout(avail.x, avail.y);
self.viewport.last_layout_size = avail;
}
draw_code_canvas(ui, idx.nodes_slice(), &mut self.viewport);
});
} else {
ctx.request_repaint();
}
if let Some(path) = pending_scan {
self.trigger_scan(path);
}
self.panels.cpu_frame_ms = unsafe { now_ms() } - frame_t0;
}
}
fn main() -> eframe::Result<()> {
let start_ms = unsafe { now_ms() };
let options = eframe::NativeOptions {
viewport: egui::ViewportBuilder::default()
.with_title("NodeCode v0.1.0")
.with_inner_size([1440.0, 860.0]),
..Default::default()
};
eframe::run_native(
"NodeCode",
options,
Box::new(move |cc| Ok(Box::new(NodeCodeApp::new(cc, start_ms)))),
)
}
