use crate::actions::open_path;
use crate::canvas::ViewportState;
use crate::ffi::{
    fmt_fixed2_spaced, fmt_kb_spaced, fmt_mb_spaced, fmt_ms_spaced, fmt_size_metric,
    fmt_u64_spaced, FileNode, LangStats, ProjectIndex,
};
use crate::inspector_data::{
    cached_tile_count, language_order, selection_summary, source_cache_bytes,
};
use crate::palette::{lang_signature_color, mix_color};
use crate::panels::UiPanelsState;
use crate::theme::{subtle_button, TEXT_ACTIVE, TEXT_DIM, TEXT_MUTED};
use egui::{Align, Layout, RichText, Sense, Ui, Vec2};

fn section_header(ui: &mut Ui, title: &str) {
    ui.add_space(5.0);
    ui.separator();
    ui.add_space(2.0);
    ui.label(
        RichText::new(title)
            .monospace()
            .size(10.5)
            .strong()
            .color(TEXT_ACTIVE),
    );
    ui.add_space(3.0);
}

fn metric_row(ui: &mut Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).monospace().size(10.0).color(TEXT_MUTED));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(value).monospace().size(10.0).color(TEXT_ACTIVE));
        });
    });
    ui.add_space(1.0);
}

fn fmt_scan_time(ms: f64) -> String {
    if ms >= 1000.0 {
        format!("{} s", fmt_fixed2_spaced(ms / 1000.0))
    } else {
        fmt_ms_spaced(ms)
    }
}

fn draw_selection(ui: &mut Ui, index: &ProjectIndex, selected_idx: usize) {
    section_header(ui, "SELECTION");
    let Some(summary) = selection_summary(index, selected_idx) else {
        ui.label(RichText::new("No selection").monospace().size(10.0).color(TEXT_MUTED));
        return;
    };
    ui.label(
        RichText::new(&summary.name)
            .monospace()
            .size(11.5)
            .strong()
            .color(TEXT_ACTIVE),
    );
    ui.label(
        RichText::new(&summary.path)
            .monospace()
            .size(9.5)
            .color(TEXT_MUTED),
    );
    ui.add_space(4.0);
    metric_row(ui, "Files", &fmt_u64_spaced(summary.files));
    metric_row(ui, "Lines", &fmt_u64_spaced(summary.lines));
    metric_row(ui, "Code", &fmt_u64_spaced(summary.code));
    metric_row(ui, "Comments", &fmt_u64_spaced(summary.comments));
    metric_row(ui, "Blanks", &fmt_u64_spaced(summary.blanks));
    metric_row(ui, "Unclassified", &fmt_u64_spaced(summary.unclassified));
    metric_row(ui, "Text", &fmt_size_metric(summary.bytes));
    metric_row(ui, "Share of lines", &format!("{:.1}%", summary.share_pct));
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if subtle_button(ui, "[ Copy Path ]", false).clicked() {
            ui.ctx().copy_text(summary.path.clone());
        }
        if subtle_button(ui, "[ Open File ]", false).clicked() {
            open_path(&summary.path);
        }
    });
}

fn draw_languages(ui: &mut Ui, index: &ProjectIndex) {
    section_header(ui, "LANGUAGES");
    let order = language_order(index);
    if order.is_empty() {
        ui.label(RichText::new("No language data").monospace().size(10.0).color(TEXT_MUTED));
        return;
    }
    let total_code = order.iter().map(|(_, code)| *code).sum::<u64>().max(1);
    for (idx, code) in order {
        let lang: &LangStats = &index.langs[idx];
        let name = lang.name_str();
        let color = mix_color((0x6A, 0x70, 0x82), lang_signature_color(&name), 0.55);
        let pct = (code as f64 / total_code as f64) * 100.0;
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(6.0), Sense::hover());
            ui.painter().rect_filled(rect, 0.0, color);
            ui.add_space(1.0);
            ui.label(RichText::new(name).monospace().size(10.0).color(TEXT_ACTIVE));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{:.1}%", pct))
                        .monospace()
                        .size(10.0)
                        .color(TEXT_MUTED),
                );
            });
        });
        ui.add_space(1.0);
    }
}

fn draw_index_section(ui: &mut Ui, index: &ProjectIndex, viewport: &ViewportState) {
    section_header(ui, "INDEX");
    let scan_ms = index.telemetry.walk_fs_ms + index.telemetry.parse_lines_ms;
    let node_bytes = index.node_capacity * std::mem::size_of::<FileNode>();
    let lang_bytes = index.lang_count.min(index.langs.len()) * std::mem::size_of::<LangStats>();
    let cache_kb = source_cache_bytes(&viewport.source_cache) as u64;
    metric_row(ui, "Scan time", &fmt_scan_time(scan_ms));
    metric_row(
        ui,
        "Line index memory",
        &fmt_mb_spaced((node_bytes + lang_bytes) as u64),
    );
    metric_row(ui, "Resident source", &fmt_kb_spaced(cache_kb));
    metric_row(ui, "Skipped binary", &fmt_u64_spaced(index.skipped_binary));
    metric_row(
        ui,
        "Skipped oversized",
        &fmt_u64_spaced(index.skipped_oversized),
    );
    metric_row(ui, "Skipped links", &fmt_u64_spaced(index.symlink_count));
    ui.add_space(2.0);
    ui.label(
        RichText::new("Lines = Code + Comments + Blanks + Unclassified")
            .monospace()
            .size(9.5)
            .color(TEXT_DIM),
    );
}

fn draw_map_graphics(ui: &mut Ui, index: &ProjectIndex, panel_state: &UiPanelsState) {
    section_header(ui, "CODE MAP & GRAPHICS RENDERER");
    metric_row(ui, "Layout prep", &fmt_ms_spaced(index.telemetry.layout_ms));
    metric_row(
        ui,
        "Cached map tiles",
        &fmt_u64_spaced(cached_tile_count(index)),
    );
    ui.add_space(2.0);
    ui.label(
        RichText::new("GPU renderer / vendor")
            .monospace()
            .size(10.0)
            .color(TEXT_MUTED),
    );
    let gpu_text = if panel_state.gpu_info.is_empty() {
        "OpenGL | context unavailable"
    } else {
        panel_state.gpu_info.as_str()
    };
    ui.label(
        RichText::new(gpu_text)
            .monospace()
            .size(9.5)
            .color(TEXT_ACTIVE),
    );
}

pub fn draw_inspector(
    ui: &mut Ui,
    index: &ProjectIndex,
    panel_state: &UiPanelsState,
    viewport: &ViewportState,
) {
    ui.label(
        RichText::new("INSPECTOR")
            .monospace()
            .size(11.5)
            .strong()
            .color(TEXT_ACTIVE),
    );
    let selected_idx = viewport
        .selected_node
        .filter(|idx| *idx < index.node_count)
        .unwrap_or_else(|| viewport.focused_dir_idx.min(index.node_count.saturating_sub(1)));
    draw_selection(ui, index, selected_idx);
    draw_languages(ui, index);
    draw_index_section(ui, index, viewport);
    draw_map_graphics(ui, index, panel_state);
}
