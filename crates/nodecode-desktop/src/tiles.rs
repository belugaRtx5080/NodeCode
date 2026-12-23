use crate::ffi::{fmt_mb_spaced, fmt_u64_spaced, FileNode};
use crate::lod::{draw_code_rect, DrawStats};
use crate::palette::{lang_palette, lang_signature_color, mix_color};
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
) {
    let fill = if selected {
        Color32::from_rgb(0x1B, 0x1E, 0x26)
    } else if hovered {
        Color32::from_rgb(0x16, 0x19, 0x20)
    } else {
        Color32::from_rgb(0x13, 0x15, 0x1B)
    };
    painter.rect_filled(node_rect, 0.0, fill);
    let stroke_col = if selected {
        Color32::from_rgb(0x4C, 0x55, 0x6A)
    } else if hovered {
        Color32::from_rgb(0x33, 0x38, 0x46)
    } else {
        Color32::from_rgb(0x24, 0x27, 0x30)
    };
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

pub fn tile_palette(
    lang_name: &str,
    selected: bool,
    hovered: bool,
    matches_search: bool,
    has_search: bool,
) -> (Color32, Color32) {
    let (mut fill, mut stroke_col) = lang_palette(lang_name, selected, hovered);
    if !matches_search {
        fill = Color32::from_rgb(0x11, 0x12, 0x16);
        stroke_col = Color32::from_rgb(0x1C, 0x1E, 0x26);
    } else if has_search {
        stroke_col = Color32::from_rgb(0x6C, 0x76, 0x90);
    }
    (fill, stroke_col)
}

pub fn draw_file_tile(
    painter: &Painter,
    node_rect: Rect,
    sw: f32,
    sh: f32,
    node: &FileNode,
    lang_name: &str,
    selected: bool,
    hovered: bool,
    matches_search: bool,
    has_search: bool,
    code_lines: &[String],
    stats: &mut DrawStats,
) {
    let sig = lang_signature_color(lang_name);
    let (fill, stroke_col) = tile_palette(lang_name, selected, hovered, matches_search, has_search);
    let target_rect = node_rect;
    painter.rect_filled(target_rect, 0.0, fill);
    painter.rect_stroke(
        target_rect,
        0.0,
        Stroke::new(1.0_f32, stroke_col),
        StrokeKind::Inside,
    );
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
    let accent = if matches_search {
        sig
    } else {
        mix_color((0x30, 0x32, 0x3A), sig, 0.35)
    };
    let accent_w = 2.0_f32.min(sw);
    if accent_w > 0.0 {
        painter.rect_filled(
            Rect::from_min_size(target_rect.min, Vec2::new(accent_w, target_rect.height())),
            0.0,
            accent,
        );
    }
    let header_h = if sh > 22.0 { 16.0 } else { 0.0 };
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
            painter.with_clip_rect(clip).text(
                Pos2::new(target_rect.min.x + 5.0, target_rect.min.y + header_h * 0.5),
                Align2::LEFT_CENTER,
                title,
                FontId::monospace(9.5),
                TEXT_ACTIVE,
            );
        }
    }
    let inner_h = sh - header_h - 4.0;
    if inner_h > 0.5 && sw > 4.0 {
        let content_left = target_rect.min.x + 3.0;
        let content_top = target_rect.min.y + header_h + 2.0;
        let content_rect = Rect::from_min_size(
            Pos2::new(content_left, content_top),
            Vec2::new((sw - 4.0).max(0.5), inner_h),
        );
        let total_lines = node.total_lines.max(1) as f32;
        let line_h = inner_h / total_lines;
        draw_code_rect(
            painter,
            target_rect,
            content_rect,
            node,
            code_lines,
            line_h,
            stats,
        );
    }
}
