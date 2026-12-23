use crate::canvas::ViewportState;
use crate::ffi::{fmt_mb_spaced, fmt_ms_spaced, fmt_u64_spaced, read_process_rss_mb, ProjectIndex};
use egui::{Color32, RichText, ScrollArea, Stroke, Ui, Vec2};

pub struct ProjectEntry {
    pub name: String,
    pub path: String,
}

pub struct UiPanelsState {
    pub projects: Vec<ProjectEntry>,
    pub active_project_idx: usize,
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
        let name = std::path::Path::new(&cwd)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "root".to_string());
        Self {
            projects: vec![ProjectEntry {
                name,
                path: cwd.clone(),
            }],
            active_project_idx: 0,
            new_path_input: cwd,
            show_profiler: true,
            show_startup_details: false,
            cpu_frame_ms: 0.0,
        }
    }
}

pub fn draw_left_project_manager(
    ui: &mut Ui,
    index: &ProjectIndex,
    panel_state: &mut UiPanelsState,
    viewport: &mut ViewportState,
    pending_scan_path: &mut Option<String>,
) {
    ui.label(
        RichText::new("PROJECTS")
            .monospace()
            .strong()
            .color(Color32::from_rgb(0xE6, 0xE8, 0xF0)),
    );
    ui.add_space(4.0);

    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut panel_state.new_path_input)
                .desired_width(145.0)
                .font(egui::TextStyle::Monospace),
        );
        if ui.button("[ ADD ]").clicked() {
            let trimmed = panel_state.new_path_input.trim().to_string();
            if !trimmed.is_empty() && std::path::Path::new(&trimmed).exists() {
                let name = std::path::Path::new(&trimmed)
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| trimmed.clone());
                panel_state.projects.push(ProjectEntry {
                    name,
                    path: trimmed.clone(),
                });
                panel_state.active_project_idx = panel_state.projects.len() - 1;
                *pending_scan_path = Some(trimmed);
            }
        }
    });

    ui.add_space(6.0);
    for (i, proj) in panel_state.projects.iter().enumerate() {
        let selected = i == panel_state.active_project_idx;
        let label = format!("{}  [{}]", proj.name, proj.path);
        if ui
            .selectable_label(selected, RichText::new(label).monospace().size(11.0))
            .clicked()
        {
            panel_state.active_project_idx = i;
            *pending_scan_path = Some(proj.path.clone());
        }
    }

    ui.separator();
    ui.label(
        RichText::new("DIRECTORY TREE")
            .monospace()
            .strong()
            .color(Color32::from_rgb(0xE6, 0xE8, 0xF0)),
    );
    ui.add_space(4.0);

    let nodes = index.nodes_slice();
    ScrollArea::vertical()
        .id_salt("dir_tree_scroll")
        .show(ui, |ui| {
            for (idx, node) in nodes.iter().enumerate() {
                if !node.is_dir {
                    continue;
                }
                let selected = viewport.selected_node == Some(idx);
                let row_text = format!("{}  |  {}", node.name_str(), fmt_mb_spaced(node.bytes));
                if ui
                    .selectable_label(selected, RichText::new(row_text).monospace().size(11.0))
                    .clicked()
                {
                    viewport.selected_node = Some(idx);
                    viewport.focus_node(node, viewport.last_layout_size);
                }
            }
        });
}

pub fn draw_right_metrics_panel(
    ui: &mut Ui,
    index: &ProjectIndex,
    panel_state: &mut UiPanelsState,
    viewport: &ViewportState,
) {
    ui.label(
        RichText::new("CODE METRICS")
            .monospace()
            .strong()
            .color(Color32::from_rgb(0xE6, 0xE8, 0xF0)),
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
            ui.label(
                RichText::new("Total Size")
                    .monospace()
                    .color(Color32::from_rgb(0x8A, 0x8F, 0xA8)),
            );
            ui.label(
                RichText::new(fmt_mb_spaced(index.total_bytes))
                    .monospace()
                    .strong(),
            );
            ui.end_row();

            ui.label(
                RichText::new("Files / Dirs")
                    .monospace()
                    .color(Color32::from_rgb(0x8A, 0x8F, 0xA8)),
            );
            ui.label(
                RichText::new(format!(
                    "{} / {}",
                    fmt_u64_spaced(index.total_files),
                    fmt_u64_spaced(index.total_dirs)
                ))
                .monospace(),
            );
            ui.end_row();

            ui.label(
                RichText::new("Pure Code")
                    .monospace()
                    .color(Color32::from_rgb(0x8A, 0x8F, 0xA8)),
            );
            ui.label(
                RichText::new(format!(
                    "{} ({:.1}%)",
                    fmt_u64_spaced(index.total_code_lines),
                    code_pct
                ))
                .monospace(),
            );
            ui.end_row();

            ui.label(
                RichText::new("Comments")
                    .monospace()
                    .color(Color32::from_rgb(0x8A, 0x8F, 0xA8)),
            );
            ui.label(
                RichText::new(format!(
                    "{} ({:.1}%)",
                    fmt_u64_spaced(index.total_comment_lines),
                    comm_pct
                ))
                .monospace(),
            );
            ui.end_row();

            ui.label(
                RichText::new("Blank Lines")
                    .monospace()
                    .color(Color32::from_rgb(0x8A, 0x8F, 0xA8)),
            );
            ui.label(
                RichText::new(format!(
                    "{} ({:.1}%)",
                    fmt_u64_spaced(index.total_blank_lines),
                    blank_pct
                ))
                .monospace(),
            );
            ui.end_row();
        });

    ui.add_space(8.0);
    ui.separator();
    ui.label(
        RichText::new("LANGUAGES")
            .monospace()
            .strong()
            .color(Color32::from_rgb(0xE6, 0xE8, 0xF0)),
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
        let ratio = (lang.bytes as f32 / max_lang_bytes as f32).clamp(0.02, 1.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("{:<11}", lang.name_str()))
                    .monospace()
                    .size(11.0),
            );
            ui.label(
                RichText::new(format!(
                    "{} loc | {}",
                    fmt_u64_spaced(lang.code_lines),
                    fmt_mb_spaced(lang.bytes)
                ))
                .monospace()
                .size(10.5)
                .color(Color32::from_rgb(0x8A, 0x8F, 0xA8)),
            );
        });
        let (bar_rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 3.0), egui::Sense::hover());
        ui.painter()
            .rect_filled(bar_rect, 0.0, Color32::from_rgb(0x13, 0x14, 0x28));
        let fill_rect = egui::Rect::from_min_size(
            bar_rect.min,
            Vec2::new(bar_rect.width() * ratio, bar_rect.height()),
        );
        ui.painter()
            .rect_filled(fill_rect, 0.0, Color32::from_rgb(0x4E, 0x58, 0x8A));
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
                    .color(Color32::from_rgb(0xE6, 0xE8, 0xF0)),
            );
            ui.label(RichText::new(node.path_str()).monospace().size(10.5));
            ui.label(
                RichText::new(format!(
                    "Size: {} | Code: {} | Comm: {} | Blank: {}",
                    fmt_mb_spaced(node.bytes),
                    fmt_u64_spaced(node.code_lines),
                    fmt_u64_spaced(node.comment_lines),
                    fmt_u64_spaced(node.blank_lines)
                ))
                .monospace()
                .size(10.5)
                .color(Color32::from_rgb(0x8A, 0x8F, 0xA8)),
            );
        }
    }

    if panel_state.show_profiler {
        ui.add_space(8.0);
        ui.separator();
        ui.label(
            RichText::new("RUNTIME PROFILER")
                .monospace()
                .strong()
.color(Color32::from_rgb(0xE6, 0xE8, 0xF0)),
);
ui.add_space(4.0);
let rss_mb = read_process_rss_mb();
let fps = if panel_state.cpu_frame_ms > 0.001 {
1000.0 / panel_state.cpu_frame_ms
} else {
0.0
};
egui::Frame::new()
.fill(Color32::from_rgb(0x13, 0x14, 0x28))
.stroke(Stroke::new(1.0_f32, Color32::from_rgb(0x28, 0x2A, 0x46)))
.inner_margin(6.0)
.corner_radius(1.0)
.show(ui, |ui| {
ui.label(
RichText::new(format!(
"Visible Elements : {}",
fmt_u64_spaced(viewport.visible_elements as u64)
))
.monospace()
.size(11.0),
);
ui.label(
RichText::new(format!("Process RAM      : {:.2} MB", rss_mb))
.monospace()
.size(11.0),
);
ui.label(
RichText::new(format!(
"CPU Frame Time   : {}",
fmt_ms_spaced(panel_state.cpu_frame_ms)
))
.monospace()
.size(11.0),
);
ui.label(
RichText::new(format!("Render Rate      : {:.0} FPS", fps))
.monospace()
.size(11.0),
);
});
}
}
