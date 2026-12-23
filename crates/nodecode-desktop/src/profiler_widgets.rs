use crate::canvas::ViewportState;
use crate::ffi::{fmt_u64_spaced, FileNode, ProjectIndex};
use crate::profiler::{core_loads, fmt_size_spaced, graph_points, ProfilerState};
use egui::{
    Align2, Color32, FontId, Pos2, Rect, RichText, ScrollArea, Sense, Shape, Stroke, StrokeKind, Ui,
    Vec2,
};

pub const BG_CARD: Color32 = Color32::from_rgb(0x16, 0x18, 0x1E);
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xE6, 0xE8, 0xF0);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0x78, 0x7D, 0x8C);
pub const BORDER_OVERLAY: Color32 = Color32::from_rgb(0x2A, 0x2D, 0x38);
const TRACK: Color32 = Color32::from_rgb(0x0B, 0x0C, 0x0F);
const BAR_FILL: Color32 = Color32::from_rgb(0x6A, 0x70, 0x86);
const GRAPH_FILL: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x27);
const GRAPH_LINE: Color32 = Color32::from_rgb(0xD4, 0xD8, 0xE2);
const TARGET_LINE: Color32 = Color32::from_rgb(0x55, 0x5A, 0x68);
const MEM_INDEX: Color32 = Color32::from_rgb(0x9A, 0xA1, 0xB4);
const MEM_CACHE: Color32 = Color32::from_rgb(0x68, 0x70, 0x88);
const MEM_UI: Color32 = Color32::from_rgb(0x44, 0x4A, 0x5E);
const MEM_OTHER: Color32 = Color32::from_rgb(0x2B, 0x2F, 0x3C);

pub fn draw_metric_bar(ui: &mut Ui, label: &str, pct: f32) {
    let pct = pct.clamp(0.0, 100.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).monospace().size(10.5).color(TEXT_SECONDARY));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(format!("{:5.1}%", pct)).monospace().size(10.5).color(TEXT_PRIMARY));
        });
    });
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 6.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 1.0, TRACK);
    let w = rect.width() * pct / 100.0;
    if w > 0.0 {
        let fill = Rect::from_min_size(rect.min, Vec2::new(w.max(2.0), rect.height()));
        painter.rect_filled(fill, 1.0, BAR_FILL);
    }
}

pub fn draw_graph(ui: &mut Ui, state: &ProfilerState) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("FRAME TIME HISTORY / 60s").monospace().size(9.5).color(TEXT_SECONDARY));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new("500 ms").monospace().size(9.5).color(TEXT_SECONDARY));
        });
    });
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 62.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 1.0, TRACK);
    painter.rect_stroke(rect, 1.0, Stroke::new(1.0_f32, BORDER_OVERLAY), StrokeKind::Inside);
    let graph = graph_points(state);
    let max_val = graph.iter().cloned().fold(16.67_f64, f64::max).max(20.0).min(60.0);
    let y_for = |v: f64| -> f32 {
        let t = (v / max_val).clamp(0.0, 1.0) as f32;
        rect.max.y - 3.0 - t * (rect.height() - 6.0)
    };
    let mid_y = y_for(max_val * 0.5);
    painter.line_segment(
        [Pos2::new(rect.min.x + 1.0, mid_y), Pos2::new(rect.max.x - 1.0, mid_y)],
        Stroke::new(1.0_f32, Color32::from_rgb(0x18, 0x1A, 0x20)),
    );
    let target_y = y_for(16.6667);
    let mut x = rect.min.x + 1.0;
    while x < rect.max.x - 1.0 {
        let x1 = (x + 5.0).min(rect.max.x - 1.0);
        painter.line_segment([Pos2::new(x, target_y), Pos2::new(x1, target_y)], Stroke::new(1.0_f32, TARGET_LINE));
        x += 10.0;
    }
    painter.text(
        Pos2::new(rect.min.x + 5.0, rect.min.y + 4.0),
        Align2::LEFT_TOP,
        format!("MAX {:.1} ms", max_val),
        FontId::monospace(9.0),
        TEXT_SECONDARY,
    );
    painter.text(
        Pos2::new(rect.max.x - 5.0, target_y - 2.0),
        Align2::RIGHT_BOTTOM,
        "16.67 ms",
        FontId::monospace(8.5),
        TEXT_SECONDARY,
    );
    let n = graph.len();
    if n >= 2 {
        let step = (rect.width() - 6.0) / (n - 1) as f32;
        let points: Vec<Pos2> = graph
            .iter()
            .enumerate()
            .map(|(i, v)| Pos2::new(rect.min.x + 3.0 + i as f32 * step, y_for(*v)))
            .collect();
        let base = rect.max.y - 2.0;
        for pair in points.windows(2) {
            let poly = vec![Pos2::new(pair[0].x, base), pair[0], pair[1], Pos2::new(pair[1].x, base)];
            painter.add(Shape::convex_polygon(poly, GRAPH_FILL, Stroke::NONE));
        }
        painter.add(Shape::line(points.clone(), Stroke::new(1.2_f32, GRAPH_LINE)));
        if let Some(last) = points.last() {
            painter.circle_filled(*last, 2.0, TEXT_PRIMARY);
        }
    }
}

fn legend_entry(ui: &mut Ui, label: &str, color: Color32, bytes: u64) {
    ui.horizontal(|ui| {
        let (sw, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
        ui.painter().rect_filled(sw, 0.0, color);
        ui.label(RichText::new(label).monospace().size(9.0).color(TEXT_SECONDARY));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(fmt_size_spaced(bytes)).monospace().size(9.0).color(TEXT_PRIMARY));
        });
    });
}

pub fn draw_memory_section(ui: &mut Ui, state: &ProfilerState, index: &ProjectIndex, viewport: &ViewportState) {
    let index_bytes = (index.node_count * std::mem::size_of::<FileNode>()) as u64;
    let cache_bytes = viewport
        .file_cache
        .values()
        .map(|v| {
            (v.capacity() * std::mem::size_of::<String>()) as u64
                + v.iter().map(|s| s.capacity() as u64).sum::<u64>()
        })
        .sum::<u64>();
    let ui_bytes = (viewport.last_layout_size.x * viewport.last_layout_size.y * 4.0).max(0.0) as u64;
    let known = index_bytes + cache_bytes + ui_bytes;
    let total = state.rss_bytes.max(known).max(1);
    let other_bytes = total.saturating_sub(known);
    ui.horizontal(|ui| {
        ui.label(RichText::new("PROCESS MEMORY / RSS").monospace().size(10.0).color(TEXT_PRIMARY));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(fmt_size_spaced(total)).monospace().size(10.0).color(TEXT_PRIMARY));
        });
    });
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 14.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 1.0, TRACK);
    let inner_x = rect.min.x + 1.0;
    let inner_w = (rect.width() - 2.0).max(1.0);
    let segs = [
        (index_bytes, MEM_INDEX),
        (cache_bytes, MEM_CACHE),
        (ui_bytes, MEM_UI),
        (other_bytes, MEM_OTHER),
    ];
    let mut acc = 0u64;
    for (i, (bytes, color)) in segs.iter().enumerate() {
        let x0 = inner_x + inner_w * (acc as f32 / total as f32);
        acc += *bytes;
        let x1 = if i == 3 { rect.max.x - 1.0 } else { inner_x + inner_w * (acc as f32 / total as f32) };
        if x1 > x0 + 0.2 {
            let seg = Rect::from_min_max(
                Pos2::new(x0, rect.min.y + 1.0),
                Pos2::new((x1 - 0.5).max(x0 + 0.2), rect.max.y - 1.0),
            );
            painter.rect_filled(seg, 0.0, *color);
        }
    }
    painter.rect_stroke(rect, 1.0, Stroke::new(1.0_f32, BORDER_OVERLAY), StrokeKind::Inside);
    ui.columns(2, |cols| {
        legend_entry(&mut cols[0], "Index Nodes", MEM_INDEX, index_bytes);
        legend_entry(&mut cols[0], "Code Text Cache", MEM_CACHE, cache_bytes);
        legend_entry(&mut cols[1], "Layout & UI Buffers", MEM_UI, ui_bytes);
        legend_entry(&mut cols[1], "System / Other", MEM_OTHER, other_bytes);
    });
}

fn draw_core_row(ui: &mut Ui, idx: usize, pct: f32) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("C{:02}", idx)).monospace().size(9.0).color(TEXT_SECONDARY));
        let (rect, _) = ui.allocate_exact_size(Vec2::new(72.0, 5.0), Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, 1.0, TRACK);
        let w = rect.width() * pct.clamp(0.0, 100.0) / 100.0;
        if w > 0.0 {
            let fill = Rect::from_min_size(rect.min, Vec2::new(w.max(1.0), rect.height()));
            painter.rect_filled(fill, 1.0, BAR_FILL);
        }
        ui.label(RichText::new(format!("{:3.0}%", pct.clamp(0.0, 100.0))).monospace().size(9.0).color(TEXT_PRIMARY));
    });
}

pub fn draw_per_core(ui: &mut Ui, state: &ProfilerState) {
    let cores = core_loads(state);
    if cores.is_empty() {
        ui.label(RichText::new("No per-core CPU data").monospace().size(10.0).color(TEXT_SECONDARY));
        return;
    }
    let half = (cores.len() + 1) / 2;
    ScrollArea::vertical()
        .id_salt("profiler_per_core_scroll")
        .max_height(170.0)
        .show(ui, |ui| {
            ui.columns(2, |cols| {
                for (i, pct) in cores[..half].iter().enumerate() {
                    draw_core_row(&mut cols[0], i, *pct);
                }
                for (i, pct) in cores[half..].iter().enumerate() {
                    draw_core_row(&mut cols[1], half + i, *pct);
                }
            });
        });
}

pub fn draw_counters(ui: &mut Ui, state: &ProfilerState, index: &ProjectIndex, viewport: &ViewportState) {
    let rows: [(&str, String); 5] = [
        ("Loaded Nodes", fmt_u64_spaced(index.node_count as u64)),
        ("Visible Elements", fmt_u64_spaced(viewport.visible_elements as u64)),
        (
            "Code Strips / Glyphs",
            format!("{} / {}", fmt_u64_spaced(viewport.code_strips as u64), fmt_u64_spaced(viewport.text_lines as u64)),
        ),
        ("Cached File Buffers", fmt_u64_spaced(viewport.file_cache.len() as u64)),
        (
            "GPU Textures / Atlases",
            format!("{} / {}", fmt_u64_spaced(state.gpu_textures as u64), fmt_u64_spaced(state.glyph_atlases as u64)),
        ),
    ];
    egui::Grid::new("profiler_counter_grid")
        .num_columns(2)
        .spacing([10.0, 3.0])
        .show(ui, |ui| {
            for (label, value) in rows {
                ui.label(RichText::new(label).monospace().size(10.0).color(TEXT_SECONDARY));
                ui.label(RichText::new(value).monospace().size(10.0).color(TEXT_PRIMARY));
                ui.end_row();
            }
        });
}
