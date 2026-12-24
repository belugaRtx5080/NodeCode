use crate::codegrid::{digit_count, plan_for_node};
use crate::ffi::FileNode;
use crate::lod::DrawStats;
use egui::{Color32, Painter, Pos2, Rect, Vec2};

fn strip_color() -> Color32 {
    Color32::from_rgba_unmultiplied(0xB6, 0xBE, 0xCE, 65)
}
const MAX_MEDIUM_STRIPS: usize = 48;
const MIN_STRIP_GAP: f32 = 2.0;
const MAX_GRID_LINES: usize = 1024;

fn line_seed(node: &FileNode, idx: usize) -> u64 {
    node.bytes.wrapping_mul(2654435761)
        ^ (node.total_lines as u64).wrapping_mul(40503)
        ^ ((node.max_line_cols as u64) << 17)
        ^ (idx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

fn resident_fraction(line: &str, text_cols: f32) -> Option<(f32, f32)> {
    if line.trim().is_empty() {
        return None;
    }
    let indent = line
        .chars()
        .take_while(|c| *c == ' ' || *c == '\t')
        .count() as f32;
    let total = line.trim_end().chars().count().max(1) as f32;
    let body = (total - indent).max(1.0);
    let start = (indent / text_cols).min(0.72);
    let width = (body / text_cols).clamp(0.04, 1.0 - start);
    Some((start, width))
}

fn synthetic_fraction(node: &FileNode, idx: usize, text_cols: f32) -> Option<(f32, f32)> {
    let total = node.total_lines.max(1) as u64;
    let blank_permille = node.blank_lines.saturating_mul(1000) / total;
    let h = line_seed(node, idx);
    if h % 1000 < blank_permille {
        return None;
    }
    let indent = ((h >> 11) % 10) as f32;
    let body = 4.0 + ((h >> 17) % 72) as f32;
    let start = (indent / text_cols).min(0.55);
    let width = (body / text_cols).clamp(0.05, 1.0 - start);
    Some((start, width))
}

pub fn draw_medium_strips(
    painter: &Painter,
    content: Rect,
    node: &FileNode,
    zoom: f32,
    resident: Option<&[String]>,
    stats: &mut DrawStats,
) {
    if content.width() <= 1.0 || content.height() <= 1.0 || zoom <= 0.0 {
        return;
    }
    let resident_len = resident.map_or(0, |lines| lines.len());
    let actual_total = (node.total_lines as usize).max(resident_len);
    let total = actual_total.clamp(1, MAX_GRID_LINES);
    let plan = plan_for_node(node, content, zoom, total);
    let cols = plan.cols.max(1);
    let rows_per_col = plan.rows_per_col.max(1);
    let line_h = plan.line_h;
    let col_w = plan.col_w;
    if line_h <= 0.0 || col_w <= 0.0 {
        return;
    }
    let digits = digit_count(total);
    let text_cols = (node.max_line_cols as f32).clamp(20.0, 120.0);
    let chars = text_cols + digits as f32 + 1.5;
    let char_w = col_w / chars.max(1.0);
    let clip = painter.clip_rect().intersect(content);
    if !clip.is_positive() {
        return;
    }
    let col_start = (((clip.min.x - content.min.x) / col_w).floor()).max(0.0) as usize;
    let col_end = ((((clip.max.x - content.min.x) / col_w).ceil()) as usize).min(cols);
    let row_start = (((clip.min.y - content.min.y) / line_h).floor()).max(0.0) as usize;
    let row_end = ((((clip.max.y - content.min.y) / line_h).ceil()) as usize).min(rows_per_col);
    let stride = (MIN_STRIP_GAP / line_h).ceil().max(1.0) as usize;
    let mut drawn = 0usize;
    for col in col_start..col_end {
        let col_x0 = content.min.x + col as f32 * col_w;
        let col_clip = Rect::from_min_size(
            Pos2::new(col_x0, clip.min.y),
            Vec2::new(col_w, clip.height()),
        )
        .intersect(clip);
        if !col_clip.is_positive() {
            continue;
        }
        let gutter_w = (digits as f32 + 1.0) * char_w;
        let text_x = col_x0 + gutter_w + 1.0;
        let text_w = (col_w - gutter_w - 2.0).max(1.0);
        let clipped = painter.with_clip_rect(col_clip);
        let mut row = row_start;
        while row < row_end {
            if drawn >= MAX_MEDIUM_STRIPS || stats.exhausted() {
                return;
            }
            let line_idx = col * rows_per_col + row;
            if line_idx >= total {
                break;
            }
            let shape = match resident.and_then(|lines| lines.get(line_idx)) {
                Some(line) => resident_fraction(line, text_cols),
                None => synthetic_fraction(node, line_idx, text_cols),
            };
            if let Some((start, width)) = shape {
                let center_y = content.min.y + (row as f32 + 0.5) * line_h;
                let y = (center_y - 0.5).round();
                if y >= col_clip.min.y - 0.5 && y <= col_clip.max.y - 0.5 {
                    let x = text_x + text_w * start;
                    let w = (text_w * width).max(1.0);
                    let strip = Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, 1.0))
                        .intersect(col_clip);
                    if strip.is_positive() && stats.consume(1) {
                        clipped.rect_filled(strip, 0.0, strip_color());
                        stats.code_strips += 1;
                        drawn += 1;
                    }
                }
            }
            row += stride;
        }
    }
}
