use crate::colormode::{dir_tile_palette, file_tile_palette, ColorMode};
use crate::ffi::{fmt_mb_spaced, fmt_u64_spaced, FileNode};
use crate::lod::{draw_code_rect, draw_placeholder, DrawStats, MIN_VISIBLE_PX};
use crate::theme::{BORDER, TEXT_ACTIVE};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};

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
        StrokeKind::Inside,
    );
    if sw >= 68.0 && sh >= 20.0 {
        let header_h = (zoom * 3.4).clamp(14.0, 18.0).min(sh);
        let header_rect = Rect::from_min_size(node_rect.min, Vec2::new(sw, header_h));
        painter.rect_filled(header_rect, 0.0, Color32::from_rgb(0x17, 0x1A, 0x21));
        painter.line_segment(
            [header_rect.left_bottom(), header_rect.right_bottom()],
            Stroke::new(1.0_f32, BORDER),
        );
        let total_loc = node.code_lines + node.comment_lines + node.blank_lines;
        let label = format!(
            "{}  |  {} loc  |  {}",
            node.name_str(),
            fmt_u64_spaced(total_loc),
            fmt_mb_spaced(node.bytes)
        );
        let clip = header_rect.intersect(painter.clip_rect());
        painter.with_clip_rect(clip).text(
            Pos2::new(header_rect.min.x + 4.0, header_rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::monospace(9.5),
            Color32::from_rgb(0xB8, 0xBD, 0xCC),
        );
    }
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
    let target_rect = node_rect;
    painter.rect_filled(target_rect, 0.0, fill);
    painter.rect_stroke(
        target_rect,
        0.0,
        Stroke::new(1.0_f32, stroke_col),
        StrokeKind::Inside,
    );
    if sw < MIN_VISIBLE_PX || sh < MIN_VISIBLE_PX {
        draw_placeholder(painter, target_rect, selected);
        return;
    }
    if sw > 12.0 && sh > 12.0 && sw < 260.0 {
        let hatch_color = Color32::from_rgba_unmultiplied(255, 255, 255, 9);
        let clip = target_rect.shrink(1.0).intersect(painter.clip_rect());
        let clipped = painter.with_clip_rect(clip);
        let mut d = 0.0_f32;
        while d < sw + sh {
            clipped.line_segment(
                [
                    Pos2::new(target_rect.min.x + d, target_rect.min.y),
                    Pos2::new(target_rect.min.x + d - sh, target_rect.max.y),
                ],
                Stroke::new(1.0_f32, hatch_color),
            );
            d += 7.0;
        }
    }
    let accent_w = (2.0_f32 * zoom).clamp(1.0, 4.0).min(sw);
    if accent_w > 0.0 {
        painter.rect_filled(
            Rect::from_min_size(target_rect.min, Vec2::new(accent_w, target_rect.height())),
            0.0,
            accent,
        );
    }
    let header_world_h = if node.h > 18.0 { 12.0 } else { 0.0 };
    let header_h = header_world_h * zoom;
    if header_h > 0.0 {
        let header_rect = Rect::from_min_size(target_rect.min, Vec2::new(sw, header_h));
        painter.rect_filled(
            header_rect,
            0.0,
            Color32::from_rgba_unmultiplied(0x0E, 0x0F, 0x12, 210),
        );
        painter.line_segment(
            [header_rect.left_bottom(), header_rect.right_bottom()],
            Stroke::new(1.0_f32, BORDER),
        );
        if sw > 52.0 {
            let title = format!("{}  ({})", node.name_str(), fmt_u64_spaced(node.code_lines));
            let clip = header_rect.intersect(painter.clip_rect());
            let title_size = (7.5 * zoom).clamp(7.0, 11.5);
            painter.with_clip_rect(clip).text(
                Pos2::new(target_rect.min.x + 5.0, target_rect.min.y + header_h * 0.5),
                Align2::LEFT_CENTER,
                title,
                FontId::monospace(title_size),
                TEXT_ACTIVE,
            );
        }
    }
    let pad_world = 2.0_f32;
    let content_w_world = (node.w - pad_world * 2.0).max(0.1);
    let content_h_world = (node.h - header_world_h - 2.0).max(0.1);
    let content_rect = Rect::from_min_size(
        Pos2::new(
            target_rect.min.x + pad_world * zoom,
            target_rect.min.y + (header_world_h + 1.0) * zoom,
        ),
        Vec2::new(content_w_world * zoom, content_h_world * zoom),
    );
    let rows = node.total_lines.max(1) as f32;
    let world_line_h = content_h_world / rows;
    let screen_line_h = world_line_h * zoom;
    draw_code_rect(
        painter,
        target_rect,
        content_rect,
        node,
        code_lines,
        screen_line_h,
        stats,
    );
}
