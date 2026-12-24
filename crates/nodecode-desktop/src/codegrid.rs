use crate::ffi::FileNode;
use crate::lod::{syntax_color, DrawStats};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Stroke};

const MAX_GRID_LINES: usize = 1024;
const COL_DIVIDER: Color32 = Color32::from_rgb(0x2C, 0x30, 0x3D);
const ROW_BASE: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x27);
const GUTTER_TEXT: Color32 = Color32::from_rgb(0x4E, 0x53, 0x62);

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

pub fn line_strip_fraction(line: &str, max_cols: usize) -> (f32, f32) {
    let trimmed = line.trim_start();
    if trimmed.is_empty() {
        return (0.6, 0.05);
    }
    let indent = line.chars().count().saturating_sub(trimmed.chars().count());
    let max_c = max_cols.max(16) as f32;
    let start = (indent as f32 / max_c).clamp(0.0, 0.72);
    let len = (trimmed.chars().count() as f32 / max_c).clamp(0.05, 1.0 - start);
    (start, len)
}

pub fn hash_fraction(index: usize) -> (f32, f32) {
    let h = index.wrapping_mul(2654435761) ^ (index >> 3);
    let start = ((h % 17) as f32) / 100.0;
    let len = 0.25 + (((h >> 8) % 65) as f32) / 100.0;
    (start, len.min(1.0 - start))
}

pub fn line_color(line: Option<&String>, index: usize) -> Color32 {
    match line {
        Some(text) => {
            let c = syntax_color(text);
            Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 205)
        }
        None => {
            let mix = 0x46 + ((index * 17) % 0x22) as u8;
            Color32::from_rgba_unmultiplied(mix, mix + 4, mix + 14, 150)
        }
    }
}

fn draw_strip_row(
    clipped: &Painter,
    x0: f32,
    y0: f32,
    row_h: f32,
    plan: &GridPlan,
    start: f32,
    len: f32,
    color: Color32,
    ghost: bool,
) {
    let bar_h = (row_h * 0.58).clamp(0.6, 3.0);
    let base_top = y0 + (row_h - bar_h) * 0.5;
    let pad_x = (plan.col_w * 0.06).clamp(0.5, 2.5);
    let usable = (plan.col_w - pad_x * 2.0).max(0.5);
    let base_rect = Rect::from_min_size(Pos2::new(x0 + pad_x, base_top), egui::Vec2::new(usable, bar_h));
    let base_alpha = if ghost { 70 } else { 255 };
    clipped.rect_filled(
        base_rect,
        0.0,
        Color32::from_rgba_unmultiplied(ROW_BASE.r(), ROW_BASE.g(), ROW_BASE.b(), base_alpha),
    );
    let sx = x0 + pad_x + usable * start;
    let sw = (usable * len).max(0.8).min((x0 + pad_x + usable - sx).max(0.8));
    let strip_rect = Rect::from_min_size(Pos2::new(sx, base_top), egui::Vec2::new(sw, bar_h));
    if ghost {
        let c = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 55);
        clipped.rect_filled(strip_rect, 0.0, c);
    } else {
        clipped.rect_filled(strip_rect, 0.0, color);
    }
}

fn draw_strips(
    painter: &Painter,
    content: Rect,
    plan: &GridPlan,
    total: usize,
    max_cols: usize,
    lines: &[String],
    stats: &mut DrawStats,
) {
    for col in 0..plan.cols {
        let x0 = content.min.x + col as f32 * plan.col_w;
        let col_rect = Rect::from_min_size(
            Pos2::new(x0, content.min.y),
            egui::Vec2::new(plan.col_w, content.height()),
        )
        .intersect(painter.clip_rect());
        if !col_rect.is_positive() {
            continue;
        }
        let clipped = painter.with_clip_rect(col_rect);
        if col > 0 {
            clipped.line_segment(
                [Pos2::new(x0, content.min.y), Pos2::new(x0, content.max.y)],
                Stroke::new(1.0_f32, COL_DIVIDER),
            );
        }
        for row in 0..plan.rows_per_col {
            let line_idx = col * plan.rows_per_col + row;
            let y0 = content.min.y + row as f32 * plan.line_h;
            if line_idx >= total {
                let (start, len) = hash_fraction(line_idx);
                draw_strip_row(
                    &clipped,
                    x0,
                    y0,
                    plan.line_h,
                    plan,
                    start,
                    len,
                    Color32::from_rgb(0x3E, 0x44, 0x55),
                    true,
                );
                continue;
            }
            let line = lines.get(line_idx);
            let (start, len) = match line {
                Some(text) => line_strip_fraction(text, max_cols),
                None => hash_fraction(line_idx),
            };
            draw_strip_row(
                &clipped,
                x0,
                y0,
                plan.line_h,
                plan,
                start,
                len,
                line_color(line, line_idx),
                false,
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
    let font = FontId::monospace(font_size.max(4.0));
    let num_font = FontId::monospace((font_size * 0.86).max(3.5));
    let gutter_cols = digits as f32 + 1.0;
    let gutter_w = gutter_cols * char_w;
    let max_chars =
        (((plan.col_w - gutter_w - 2.0).max(0.0)) / char_w.max(0.01)).floor().max(0.0) as usize;
    for col in 0..plan.cols {
        let x0 = content.min.x + col as f32 * plan.col_w;
        let col_rect = Rect::from_min_size(
            Pos2::new(x0, content.min.y),
            egui::Vec2::new(plan.col_w, content.height()),
        )
        .intersect(painter.clip_rect());
        if !col_rect.is_positive() {
            continue;
        }
        let clipped = painter.with_clip_rect(col_rect);
        if col > 0 {
            clipped.line_segment(
                [Pos2::new(x0, content.min.y), Pos2::new(x0, content.max.y)],
                Stroke::new(1.0_f32, COL_DIVIDER),
            );
        }
        for row in 0..plan.rows_per_col {
            let line_idx = col * plan.rows_per_col + row;
            if line_idx >= total {
                break;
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
            } else {
                let (start, len) = hash_fraction(line_idx);
                let bar_h = (plan.line_h * 0.45).clamp(0.6, 2.2);
                let pad_x = (plan.col_w * 0.06).clamp(0.5, 2.5);
                let usable = (plan.col_w - pad_x * 2.0).max(0.5);
                let base_top = center_y - bar_h * 0.5;
                clipped.rect_filled(
                    Rect::from_min_size(Pos2::new(x0 + pad_x, base_top), egui::Vec2::new(usable, bar_h)),
                    0.0,
                    ROW_BASE,
                );
                clipped.rect_filled(
                    Rect::from_min_size(
                        Pos2::new(x0 + pad_x + usable * start, base_top),
                        egui::Vec2::new((usable * len).max(0.8), bar_h),
                    ),
                    0.0,
                    line_color(None, line_idx),
                );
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
    if plan.line_h >= 4.2 && font_size >= 4.0 {
        draw_text_grid(
            painter, content, &plan, total, lines, char_w, font_size, digits, stats,
        );
    } else {
        draw_strips(painter, content, &plan, total, max_cols, lines, stats);
    }
}
