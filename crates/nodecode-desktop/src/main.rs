mod canvas;
mod ffi;
mod panels;
use canvas::{draw_code_canvas, ViewportState};
use eframe::egui;
use egui::{Button, Color32, CornerRadius, RichText, Stroke};
use ffi::{fmt_mb_spaced, fmt_ms_spaced, fmt_u64_spaced, now_ms, ProjectIndex};
use panels::{draw_left_project_manager, draw_right_metrics_panel, ProjectEntry, UiPanelsState};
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
apply_low_profile_theme(&cc.egui_ctx);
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
fn subtle_btn(text: &str, active: bool) -> Button<'static> {
let fill = if active {
Color32::from_rgb(0x25, 0x27, 0x31)
} else {
Color32::TRANSPARENT
};
let fg = if active {
Color32::from_rgb(0xDE, 0xE1, 0xEA)
} else {
Color32::from_rgb(0x82, 0x87, 0x96)
};
Button::new(RichText::new(text.to_string()).monospace().size(11.0).color(fg))
.fill(fill)
.stroke(Stroke::NONE)
.corner_radius(CornerRadius::same(1))
}
fn apply_low_profile_theme(ctx: &egui::Context) {
let mut style = (*ctx.style()).clone();
style.visuals.dark_mode = true;
style.visuals.window_fill = Color32::from_rgb(0x16, 0x17, 0x1C);
style.visuals.panel_fill = Color32::from_rgb(0x16, 0x17, 0x1C);
style.visuals.extreme_bg_color = Color32::from_rgb(0x12, 0x13, 0x17);
style.visuals.faint_bg_color = Color32::from_rgb(0x1A, 0x1B, 0x21);
let sharp = CornerRadius::same(1);
style.visuals.window_corner_radius = sharp;
style.visuals.menu_corner_radius = sharp;
style.visuals.widgets.noninteractive.corner_radius = sharp;
style.visuals.widgets.inactive.corner_radius = sharp;
style.visuals.widgets.hovered.corner_radius = sharp;
style.visuals.widgets.active.corner_radius = sharp;
style.visuals.widgets.open.corner_radius = sharp;
style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(0x1B, 0x1C, 0x23);
style.visuals.widgets.inactive.bg_stroke = Stroke::NONE;
style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x22, 0x24, 0x2D);
style.visuals.widgets.hovered.bg_stroke = Stroke::NONE;
style.visuals.widgets.active.bg_fill = Color32::from_rgb(0x28, 0x2B, 0x36);
style.visuals.widgets.active.bg_stroke = Stroke::NONE;
style.visuals.selection.bg_fill = Color32::from_rgb(0x26, 0x29, 0x34);
style.visuals.selection.stroke = Stroke::NONE;
style.visuals.window_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0x22, 0x24, 0x2C));
style.visuals.widgets.noninteractive.bg_stroke =
Stroke::new(1.0_f32, Color32::from_rgb(0x22, 0x24, 0x2C));
style.visuals.window_shadow = egui::Shadow::NONE;
style.visuals.popup_shadow = egui::Shadow::NONE;
ctx.set_style(style);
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
.fill(Color32::from_rgb(0x15, 0x16, 0x1B))
.stroke(Stroke::new(1.0_f32, Color32::from_rgb(0x21, 0x23, 0x2B)))
.inner_margin(egui::Margin::symmetric(8, 2)),
)
.show(ctx, |ui| {
ui.horizontal_centered(|ui| {
ui.label(
RichText::new("NODECODE v0.3.0")
.monospace()
.size(11.0)
.color(Color32::from_rgb(0x8E, 0x93, 0xA4)),
);
ui.separator();
for i in 0..self.panels.projects.len() {
let active = i == self.panels.active_project_idx;
let name = self.panels.projects[i].name.clone();
if ui.add(subtle_btn(&name, active)).clicked() {
self.panels.active_project_idx = i;
pending_scan = Some(self.panels.projects[i].path.clone());
}
}
ui.separator();
if ui.add(subtle_btn("2D", !self.viewport.is_3d)).clicked() {
self.viewport.is_3d = false;
}
if ui.add(subtle_btn("3D", self.viewport.is_3d)).clicked() {
self.viewport.is_3d = true;
}
if ui.add(subtle_btn("Reset", false)).clicked() {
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
if ui
.add(subtle_btn("Profiler", self.panels.show_profiler))
.clicked()
{
self.panels.show_profiler = !self.panels.show_profiler;
}
if !idx.is_scanning_now() {
let st = format!("Startup {}", fmt_ms_spaced(idx.telemetry.total_ms));
if ui
.add(subtle_btn(&st, self.panels.show_startup_details))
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
.fill(Color32::from_rgb(0x15, 0x16, 0x1B))
.stroke(Stroke::new(1.0_f32, Color32::from_rgb(0x21, 0x23, 0x2B)))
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
.color(Color32::from_rgb(0x6E, 0x73, 0x84)),
);
ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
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
.color(Color32::from_rgb(0xC8, 0xCD, 0xDC)),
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
.color(Color32::from_rgb(0x7E, 0x83, 0x94)),
);
}
});
});
});
if self.panels.show_startup_details {
egui::Window::new("STARTUP TELEMETRY")
.collapsible(false)
.resizable(false)
.show(ctx, |ui| {
let t = idx.telemetry;
ui.label(
RichText::new(format!("Window / GPU Init : {}", fmt_ms_spaced(t.init_ms)))
.monospace()
.size(11.0),
);
ui.label(
RichText::new(format!("Filesystem Walk   : {}", fmt_ms_spaced(t.walk_fs_ms)))
.monospace()
.size(11.0),
);
ui.label(
RichText::new(format!(
"Line & AST Parse  : {}",
fmt_ms_spaced(t.parse_lines_ms)
))
.monospace()
.size(11.0),
);
ui.label(
RichText::new(format!("2D/3D Layout      : {}", fmt_ms_spaced(t.layout_ms)))
.monospace()
.size(11.0),
);
ui.separator();
ui.label(
RichText::new(format!("Total Ready Time  : {}", fmt_ms_spaced(t.total_ms)))
.monospace()
.size(11.0)
.strong(),
);
});
}
egui::SidePanel::left("left_projects_panel")
.default_width(210.0)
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
.default_width(245.0)
.resizable(true)
.show(ctx, |ui| {
draw_right_metrics_panel(ui, &idx, &mut self.panels, &self.viewport);
});
egui::CentralPanel::default()
.frame(egui::Frame::NONE.fill(Color32::from_rgb(0x12, 0x13, 0x17)))
.show(ctx, |ui| {
let avail = ui.available_size();
if (avail - self.viewport.last_layout_size).length() > 4.0 && idx.node_count > 0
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
.with_title("NodeCode v0.3.0")
.with_inner_size([1440.0, 900.0]),
..Default::default()
};
eframe::run_native(
"NodeCode",
options,
Box::new(move |cc| Ok(Box::new(NodeCodeApp::new(cc, start_ms)))),
)
}
