use crate::ffi::FileNode;
use crate::lod::{syntax_color, DrawStats};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, Vec2};

const MAX_GRID_LINES: usize = 1024;
const OVERVIEW_STRIPS: usize = 4;
const COL_DIVIDER: Color32 = Color32::from_rgb(0x23, 0x26, 0x30);
fn hairline_color() -> Color32 {
    Color32::from_rgba_unmultiplied(0x7E, 0x89, 0xA3, 42)
}
const GUTTER_TEXT: Color32 = Color32::from_rgb(0x62, 0x68, 0x78);

pub struct GridPlan {
    pub cols: usize,
    pub rows_per_col: usize,
    pub line_h: f32,
    pub col_w: f32,
}

pub fn digit_count(value: usize) -> usize {
    let mut n = value.max(1);
    let mut digits = 1usize;
    while n >= 10 {
        n /= 10;
        digits += 1;
    }
    digits
}

pub fn plan_grid(content: Rect, total_lines: usize, max_cols: usize) -> GridPlan {
    let total = total_lines.max(1);
    let width = content.width().max(1.0);
    let height = content.height().max(1.0);
    let text_cols = (max_cols as f32).clamp(20.0, 120.0);
    let gutter_cols = digit_count(total) as f32 + 1.0;
    let chars = text_cols + gutter_cols;
    let aspect = width / height;
    let ideal = ((aspect * total as f32) / (chars * 0.48)).sqrt();
    let max_by_rows = ((total as f32) / 4.0).ceil().max(1.0) as usize;
    let mut cols = ideal.round().max(1.0) as usize;
    cols = cols.min(64).min(max_by_rows.max(1)).min(total).max(1);
    let rows_per_col = (total + cols - 1) / cols;
    let used_cols = (total + rows_per_col - 1) / rows_per_col;
    let cols = used_cols.max(1);
    GridPlan {
        cols,
        rows_per_col,
        line_h: height / rows_per_col as f32,
        col_w: width / cols as f32,
    }
}

pub fn hash_fraction(index: usize) -> (f32, f32) {
    let h = index.wrapping_mul(2654435761) ^ (index >> 3);
    let start = ((h % 17) as f32) / 100.0;
    let len = 0.25 + (((h >> 8) % 65) as f32) / 100.0;
    (start, len.min(1.0 - start))
}

pub fn line_color(line: Option<&String>, _index: usize) -> Color32 {
    match line {
        Some(text) => {
            let c = syntax_color(text);
            Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 220)
        }
        None => hairline_color(),
    }
}

pub fn estimate_font_size(node: &FileNode, zoom: f32, content: Rect) -> f32 {
    let actual_total = node.total_lines.max(1) as usize;
    let total = actual_total.clamp(1, MAX_GRID_LINES);
    let max_cols = (node.max_line_cols as usize).max(16);
    let plan = if node.grid_cols > 0 && node.grid_rows_per_col > 0 {
        GridPlan {
            cols: node.grid_cols as usize,
            rows_per_col: node.grid_rows_per_col as usize,
            line_h: node.grid_line_h * zoom,
            col_w: node.grid_col_w * zoom,
        }
    } else {
        plan_grid(content, total, max_cols)
    };
    let digits = digit_count(total);
    let text_cols = (max_cols as f32).clamp(20.0, 120.0);
    let chars = text_cols + digits as f32 + 1.0 + 0.5;
    let char_w = plan.col_w / chars;
    (plan.line_h * 0.82).min(char_w / 0.60)
}

fn draw_overview_strips(painter: &Painter, content: Rect, node: &FileNode, stats: &mut DrawStats) {
    let clip = painter.clip_rect().intersect(content);
    if !clip.is_positive() {
        return;
    }
    let seed = (node.bytes as usize)
        ^ ((node.total_lines as usize) << 7)
        ^ ((node.max_line_cols as usize) << 13);
    let strip_h = content.height() / OVERVIEW_STRIPS as f32;
    for i in 0..OVERVIEW_STRIPS {
        if !stats.consume(1) {
            return;
        }
        let (start, len) = hash_fraction(seed.wrapping_add(i * 37));
        let y = content.min.y + (i as f32 + 0.22) * strip_h;
        let band_h = (strip_h * 0.34).clamp(0.6, 2.5);
        let usable = content.width() * 0.92;
        let x = content.min.x + content.width() * 0.04 + usable * start * 0.72;
        let max_w = (content.max.x - x).max(1.0);
        let w = (usable * (0.22 + 0.72 * len)).max(1.0).min(max_w);
        let strip = Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, band_h)).intersect(clip);
        if strip.is_positive() {
            let alpha = (64 + i as u8 * 12).min(112);
            painter.rect_filled(
                strip,
                0.0,
                Color32::from_rgba_unmultiplied(0x7E, 0x89, 0xA3, alpha),
            );
            stats.code_strips += 1;
        }
    }
}

fn draw_text_grid(
    painter: &Painter,
    content: Rect,
    plan: &GridPlan,
    total: usize,
    lines: &[String],
    char_w: f32,
    font_size: f32,
    digits: usize,
    stats: &mut DrawStats,
) {
    let clip = painter.clip_rect().intersect(content);
    if !clip.is_positive() || plan.col_w <= 0.0 || plan.line_h <= 0.0 {
        return;
    }
    let font = FontId::monospace(font_size.max(5.5));
    let num_font = FontId::monospace((font_size * 0.86).max(4.5));
    let gutter_cols = digits as f32 + 1.0;
    let gutter_w = gutter_cols * char_w;
    let max_chars =
        (((plan.col_w - gutter_w - 2.0).max(0.0)) / char_w.max(0.01)).floor().max(0.0) as usize;
    let col_start = (((clip.min.x - content.min.x) / plan.col_w).floor()).max(0.0) as usize;
    let col_end = (((clip.max.x - content.min.x) / plan.col_w).ceil() as usize).min(plan.cols);
    let row_start = (((clip.min.y - content.min.y) / plan.line_h).floor()).max(0.0) as usize;
    let row_end = (((clip.max.y - content.min.y) / plan.line_h).ceil() as usize)
        .min(plan.rows_per_col);
    for col in col_start..col_end {
        let x0 = content.min.x + col as f32 * plan.col_w;
        let col_rect = Rect::from_min_size(
            Pos2::new(x0, clip.min.y),
            Vec2::new(plan.col_w, clip.height()),
        )
        .intersect(clip);
        if !col_rect.is_positive() {
            continue;
        }
        let clipped = painter.with_clip_rect(col_rect);
        if col > 0 {
            if !stats.consume(1) {
                return;
            }
            clipped.line_segment(
                [Pos2::new(x0, content.min.y), Pos2::new(x0, content.max.y)],
                Stroke::new(1.0_f32, COL_DIVIDER),
            );
        }
        for row in row_start..row_end {
            let line_idx = col * plan.rows_per_col + row;
            if line_idx >= total {
                break;
            }
            if !stats.consume(2) {
                return;
            }
            let center_y = content.min.y + (row as f32 + 0.5) * plan.line_h;
            let label = format!("{:>width$}", line_idx + 1, width = digits);
            clipped.text(
                Pos2::new(x0 + gutter_w - 2.0, center_y),
                Align2::RIGHT_CENTER,
                label,
                num_font.clone(),
                GUTTER_TEXT,
            );
            if let Some(line) = lines.get(line_idx) {
                if max_chars > 0 && !line.trim().is_empty() {
                    let visible: String = line.chars().take(max_chars).collect();
                    clipped.text(
                        Pos2::new(x0 + gutter_w + 1.0, center_y),
                        Align2::LEFT_CENTER,
                        visible,
                        font.clone(),
                        syntax_color(line),
                    );
                    stats.text_lines += 1;
                }
                stats.code_strips += 1;
            }
        }
    }
}

pub fn draw_code_grid(
    painter: &Painter,
    content: Rect,
    node: &FileNode,
    zoom: f32,
    lines: &[String],
    stats: &mut DrawStats,
) {
    if content.width() <= 1.0 || content.height() <= 1.0 || zoom <= 0.0 {
        return;
    }
    let actual_total = node.total_lines.max(lines.len() as u32) as usize;
    let total = actual_total.clamp(1, MAX_GRID_LINES);
    let max_cols = (node.max_line_cols as usize).max(16);
    let plan = if node.grid_cols > 0 && node.grid_rows_per_col > 0 {
        GridPlan {
            cols: node.grid_cols as usize,
            rows_per_col: node.grid_rows_per_col as usize,
            line_h: node.grid_line_h * zoom,
            col_w: node.grid_col_w * zoom,
        }
    } else {
        plan_grid(content, total, max_cols)
    };
    let digits = digit_count(total);
    let text_cols = (max_cols as f32).clamp(20.0, 120.0);
    let chars = text_cols + digits as f32 + 1.0 + 0.5;
    let char_w = plan.col_w / chars;
    let font_size = (plan.line_h * 0.82).min(char_w / 0.60);
    if font_size >= 6.0 && !lines.is_empty() {
        draw_text_grid(
            painter, content, &plan, total, lines, char_w, font_size, digits, stats,
        );
    } else {
        draw_overview_strips(painter, content, node, stats);
    }
}

pub fn draw_text_overlay(
    painter: &Painter,
    content: Rect,
    node: &FileNode,
    zoom: f32,
    lines: &[String],
    stats: &mut DrawStats,
) {
    if content.width() <= 1.0 || content.height() <= 1.0 || zoom <= 0.0 || lines.is_empty() {
        return;
    }
    let actual_total = node.total_lines.max(lines.len() as u32) as usize;
    let total = actual_total.clamp(1, MAX_GRID_LINES);
    let max_cols = (node.max_line_cols as usize).max(16);
    let plan = if node.grid_cols > 0 && node.grid_rows_per_col > 0 {
        GridPlan {
            cols: node.grid_cols as usize,
            rows_per_col: node.grid_rows_per_col as usize,
            line_h: node.grid_line_h * zoom,
            col_w: node.grid_col_w * zoom,
        }
    } else {
        plan_grid(content, total, max_cols)
    };
    let digits = digit_count(total);
    let text_cols = (max_cols as f32).clamp(20.0, 120.0);
    let chars = text_cols + digits as f32 + 1.0 + 0.5;
    let char_w = plan.col_w / chars;
    let font_size = (plan.line_h * 0.82).min(char_w / 0.60);
    if font_size >= 6.0 {
        draw_text_grid(
            painter, content, &plan, total, lines, char_w, font_size, digits, stats,
        );
    }
}
