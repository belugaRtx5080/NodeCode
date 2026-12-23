use crate::canvas::lang_palette;
use crate::ffi::{fmt_mb_spaced, fmt_u64_spaced, FileNode};
use crate::lod::{draw_macro_strips, draw_micro_code, micro_font_size, MICRO_FONT_THRESHOLD};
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
    is_3d: bool,
    code_lines: &[String],
) {
    let sig = crate::canvas::lang_signature_color(lang_name);
    let (mut fill, mut stroke_col) = lang_palette(lang_name, selected, hovered);
    if !matches_search {
        fill = Color32::from_rgb(0x11, 0x12, 0x16);
        stroke_col = Color32::from_rgb(0x1C, 0x1E, 0x26);
    } else if has_search {
        stroke_col = Color32::from_rgb(0x6C, 0x76, 0x90);
    }
    let lines_total = node.code_lines + node.comment_lines + node.blank_lines;
    let target_rect = if is_3d && sw > 3.0 && sh > 3.0 {
        let extrusion = ((lines_total as f32).sqrt() * 0.85 * zoom.sqrt()).clamp(3.0, 46.0);
        let top_rect = node_rect.translate(Vec2::new(-extrusion * 0.30, -extrusion));
        painter.rect_filled(node_rect, 0.0, Color32::from_rgb(0x10, 0x11, 0x15));
        let edge = Stroke::new(1.0_f32, Color32::from_rgb(0x25, 0x28, 0x32));
        painter.line_segment([node_rect.left_bottom(), top_rect.left_bottom()], edge);
        painter.line_segment([node_rect.right_bottom(), top_rect.right_bottom()], edge);
        painter.line_segment([node_rect.right_top(), top_rect.right_top()], edge);
        top_rect
    } else {
        node_rect
    };
    painter.rect_filled(target_rect, 0.0, fill);
    painter.rect_stroke(
        target_rect,
        0.0,
        Stroke::new(1.0_f32, stroke_col),
        StrokeKind::Inside,
    );
    if sw > 12.0 && sh > 12.0 && sw < 220.0 {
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
        crate::canvas::mix_color((0x30, 0x32, 0x3A), sig, 0.35)
    };
    let accent_w = 2.0_f32.min(sw);
    if accent_w > 0.0 {
        painter.rect_filled(
            Rect::from_min_size(target_rect.min, Vec2::new(accent_w, target_rect.height())),
            0.0,
            accent,
        );
    }
    let show_title = sw > 44.0 && sh > 14.0;
    let title_h = if show_title {
        (zoom * 3.2).clamp(10.0, 16.0).min(sh * 0.5)
    } else {
        0.0
    };
    if show_title {
        let title_rect = Rect::from_min_size(target_rect.min, Vec2::new(sw, title_h));
        painter.rect_filled(
            title_rect,
            0.0,
            Color32::from_rgba_unmultiplied(0x0E, 0x0F, 0x12, 185),
        );
        let title = format!("{}  ({})", node.name_str(), fmt_u64_spaced(node.code_lines));
        let clip = title_rect.intersect(painter.clip_rect());
        painter.with_clip_rect(clip).text(
            Pos2::new(target_rect.min.x + 5.0, target_rect.min.y + 1.0),
            Align2::LEFT_TOP,
            title,
            FontId::monospace(9.5),
            TEXT_ACTIVE,
        );
    }
    let content_left = target_rect.min.x + if sw > 6.0 { 3.0 } else { 1.0 };
    let content_top = target_rect.min.y + title_h;
    let content_rect = Rect::from_min_max(
        Pos2::new(content_left, content_top),
        Pos2::new(target_rect.max.x - 1.0, target_rect.max.y - 1.0),
    );
    if content_rect.is_positive() {
        let font_size = micro_font_size(zoom);
        let use_micro =
            sw >= 110.0 && font_size >= MICRO_FONT_THRESHOLD && sh >= 14.0 && sh > title_h + 2.0;
        if use_micro {
            draw_micro_code(painter, content_rect, code_lines, zoom);
        } else if sh >= 4.0 {
            draw_macro_strips(painter, content_rect, code_lines, zoom);
        }
    }
}
