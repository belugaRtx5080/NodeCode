use crate::codegrid::draw_code_grid;
use crate::colormode::{dir_tile_palette, file_tile_palette, ColorMode};
use crate::ffi::{fmt_mb_spaced, fmt_u64_spaced, FileNode};
use crate::lod::DrawStats;
use crate::theme::BORDER;
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};

const DIR_HEADER_WORLD_H: f32 = 14.0;

pub fn draw_directory_tile(
    painter: &Painter,
    node_rect: Rect,
    sw: f32,
    sh: f32,
    zoom: f32,
    selected: bool,
    hovered: bool,
    node: &FileNode,
    mode: ColorMode,
    depth: usize,
) {
    let (fill, stroke_col) = dir_tile_palette(depth, mode, selected, hovered);
    painter.rect_filled(node_rect, 0.0, fill);
    painter.rect_stroke(
        node_rect,
        0.0,
        Stroke::new(1.0_f32, stroke_col),
        StrokeKind::Middle,
    );
    draw_directory_header(painter, node_rect, sw, sh, zoom, node);
}

pub fn draw_directory_header(
    painter: &Painter,
    node_rect: Rect,
    sw: f32,
    sh: f32,
    zoom: f32,
    node: &FileNode,
) {
    if sw < 48.0 || sh < 16.0 {
        return;
    }
    let header_h = (DIR_HEADER_WORLD_H * zoom).clamp(11.0, 20.0).min(sh).round();
    if header_h < 8.0 {
        return;
    }
    let header_rect = Rect::from_min_size(node_rect.min, Vec2::new(sw, header_h));
    let clip = header_rect
        .intersect(node_rect)
        .intersect(painter.clip_rect());
    if !clip.is_positive() {
        return;
    }
    let clipped = painter.with_clip_rect(clip);
    clipped.rect_filled(header_rect, 0.0, Color32::from_rgb(0x1A, 0x1D, 0x24));
    let separator = Rect::from_min_size(
        Pos2::new(header_rect.min.x, header_rect.max.y - 1.0),
        Vec2::new(header_rect.width().max(1.0), 1.0),
    );
    clipped.rect_filled(separator, 0.0, BORDER);
    let total_loc = node.code_lines + node.comment_lines + node.blank_lines;
    let label = format!(
        "{}  |  {} loc  |  {}",
        node.name_str(),
        fmt_u64_spaced(total_loc),
        fmt_mb_spaced(node.bytes)
    );
    let font_size = (7.5 * zoom).clamp(7.5, 10.5);
    clipped.text(
        Pos2::new(header_rect.min.x + 4.0, header_rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::monospace(font_size),
        Color32::from_rgb(0xD6, 0xDA, 0xE6),
    );
}

pub fn draw_file_tile(
    painter: &Painter,
    node_rect: Rect,
    sw: f32,
    sh: f32,
    zoom: f32,
    node: &FileNode,
    lang_name: &str,
    selected: bool,
    hovered: bool,
    matches_search: bool,
    has_search: bool,
    mode: ColorMode,
    depth: usize,
    code_lines: &[String],
    stats: &mut DrawStats,
) {
    let (fill, stroke_col, accent) = file_tile_palette(
        node,
        lang_name,
        mode,
        depth,
        selected,
        hovered,
        matches_search,
        has_search,
    );
    painter.rect_filled(node_rect, 0.0, fill);
    let border_col = if selected { accent } else { stroke_col };
    painter.rect_stroke(
        node_rect,
        0.0,
        Stroke::new(1.0_f32, border_col),
        StrokeKind::Middle,
    );
    if sw <= 1.0 || sh <= 1.0 {
        return;
    }
    painter.line_segment(
        [node_rect.left_top(), node_rect.right_top()],
        Stroke::new(1.0_f32, accent),
    );
    let inset = 2.0 * zoom;
    let content_rect = Rect::from_min_max(node_rect.min + Vec2::splat(inset), node_rect.max - Vec2::splat(inset));
    if content_rect.width() <= 0.5 || content_rect.height() <= 0.5 {
        return;
    }
    draw_code_grid(painter, content_rect, node, zoom, code_lines, stats);
}
