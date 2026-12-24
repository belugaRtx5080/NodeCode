use crate::codegrid::{digit_count, hash_fraction, line_color, line_strip_fraction, plan_grid};
use crate::ffi::FileNode;
use crate::lod::{syntax_color, DrawStats, FONT_CHAR_RATIO};
use egui::epaint::TextShape;
use egui::{Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2};

const MAX_GRID_LINES: usize = 1024;
const COL_DIVIDER: Color32 = Color32::from_rgb(0x2C, 0x30, 0x3D);
const GUTTER_TEXT: Color32 = Color32::from_rgb(0x55, 0x5A, 0x68);

fn draw_projected_quad<F>(painter: &Painter, project: &F, u0: f32, v0: f32, u1: f32, v1: f32, fill: Color32)
where F: Fn(f32, f32) -> Option<Pos2> {
    let (Some(a), Some(b), Some(c), Some(d)) = (
        project(u0, v0),
        project(u1, v0),
        project(u1, v1),
        project(u0, v1),
    ) else {
        return;
    };
    let mut pts = [a, b, c, d];
    let mut area = 0.0f32;
    for i in 0..4 {
        let p = pts[i];
        let q = pts[(i + 1) % 4];
        area += p.x * q.y - q.x * p.y;
    }
    if area < 0.0 {
        pts.swap(1, 3);
    }
    painter.add(Shape::convex_polygon(
        pts.to_vec(),
        fill,
        Stroke::NONE,
    ));
}

fn draw_projected_line<F>(painter: &Painter, project: &F, u0: f32, v0: f32, u1: f32, v1: f32, stroke: Stroke)
where F: Fn(f32, f32) -> Option<Pos2> {
    if let (Some(a), Some(b)) = (project(u0, v0), project(u1, v1)) {
        painter.line_segment([a, b], stroke);
    }
}

fn draw_surface_text(
    painter: &Painter,
    anchor: Pos2,
    angle: f32,
    text: String,
    font: FontId,
    color: Color32,
) {
    let galley = painter.layout_no_wrap(text, font, color);
    let h = galley.size().y;
    let ca = angle.cos();
    let sa = angle.sin();
    let offset = Vec2::new(sa * h * 0.5, -ca * h * 0.5);
    let pos = anchor + offset;
    painter.add(Shape::Text(
        TextShape::new(pos, galley, color).with_angle(angle),
    ));
}

fn draw_text_surface<F>(
    clipped: &Painter, project: &F, cols: usize, rows_per_col: usize, total: usize,
    lines: &[String], digits: usize, chars: f32, col_w_px: f32, font_size: f32,
    line_h_px: f32, stats: &mut DrawStats,
) where F: Fn(f32, f32) -> Option<Pos2> {
    let font = FontId::monospace(font_size.max(4.0));
    let num_size = (font_size * 0.86).max(3.5);
    let num_font = FontId::monospace(num_size);
    let gutter_cols = digits as f32 + 1.0;
    let gutter_frac = (gutter_cols / chars.max(1.0)).clamp(0.0, 0.75);
    let char_w = col_w_px / chars.max(1.0);
    let max_chars = (((col_w_px * (1.0 - gutter_frac) - 2.0).max(0.0)) / char_w.max(0.01))
        .floor()
        .max(0.0) as usize;
    for col in 0..cols {
        let col_start = col as f32 / cols as f32;
        let col_end = (col + 1) as f32 / cols as f32;
        let gutter_end = col_start + (col_end - col_start) * gutter_frac;
        for row in 0..rows_per_col {
            let line_idx = col * rows_per_col + row;
            if line_idx >= total {
                break;
            }
            let v = (row as f32 + 0.5) / rows_per_col as f32;
            let (Some(p_left), Some(p_right)) = (project(col_start, v), project(col_end, v))
            else {
                continue;
            };
            let delta = p_right - p_left;
            let width = delta.length();
            if width <= 0.5 {
                continue;
            }
            let dir = delta / width;
            let angle = dir.y.atan2(dir.x);
            if let Some(gutter_pos) = project(gutter_end, v) {
                let label = format!("{:>width$}", line_idx + 1, width = digits);
                let num_w = label.chars().count() as f32 * num_size * FONT_CHAR_RATIO;
                let anchor = gutter_pos - dir * num_w - dir * 1.0;
                draw_surface_text(
                    clipped,
                    anchor,
                    angle,
                    label,
                    num_font.clone(),
                    GUTTER_TEXT,
                );
            }
            let line = lines.get(line_idx);
            match line {
                Some(text) => {
                    if let Some(origin) = project(gutter_end, v) {
                        let visible: String = text.chars().take(max_chars).collect();
                        if !visible.trim().is_empty() {
                            draw_surface_text(
                                clipped,
                                origin + dir * 1.0,
                                angle,
                                visible,
                                font.clone(),
                                syntax_color(text),
                            );
                            stats.text_lines += 1;
                        }
                    }
                    stats.code_strips += 1;
                }
                None => {
                    let band_h = (line_h_px * 0.58).clamp(0.6, 3.0) / (line_h_px * rows_per_col as f32);
                    let v0 = (v - band_h * 0.5).clamp(0.0, 1.0);
                    let v1 = (v + band_h * 0.5).clamp(0.0, 1.0);
                    let (start, len) = hash_fraction(line_idx);
                    let u0 = col_start + (col_end - col_start) * (0.06 + 0.88 * start);
                    let u1 = (u0 + (col_end - col_start) * 0.88 * len).min(col_end);
                    draw_projected_quad(
                        clipped,
                        project,
                        u0,
                        v0,
                        u1,
                        v1,
                        line_color(None, line_idx),
                    );
                    stats.code_strips += 1;
                }
            }
        }
    }
}

fn draw_strip_surface<F>(
    clipped: &Painter, project: &F, cols: usize, rows_per_col: usize, total: usize,
    lines: &[String], max_cols: usize, face_h: f32, col_w_px: f32, stats: &mut DrawStats,
) where F: Fn(f32, f32) -> Option<Pos2> {
    let max_rows = ((face_h / 1.6).floor() as usize).clamp(1, rows_per_col);
    let render_rows = rows_per_col.min(max_rows.max(4));
    let pad_frac = (col_w_px * 0.06).clamp(0.5, 2.5) / col_w_px.max(1.0);
    let usable = (1.0 - pad_frac * 2.0).max(0.2);
    for col in 0..cols {
        let col_start = col as f32 / cols as f32;
        let col_end = (col + 1) as f32 / cols as f32;
        for rr in 0..render_rows {
            let src_row = (rr * rows_per_col) / render_rows;
            let line_idx = col * rows_per_col + src_row;
            if line_idx >= total {
                continue;
            }
            let line = lines.get(line_idx);
            let (start, len) = match line {
                Some(text) => line_strip_fraction(text, max_cols),
                None => hash_fraction(line_idx),
            };
            let u0 = col_start + (col_end - col_start) * (pad_frac + usable * start);
            let u1 = (u0 + (col_end - col_start) * usable * len).min(col_end);
            let v_center = (rr as f32 + 0.5) / render_rows as f32;
            let half = 0.30 / render_rows as f32;
            draw_projected_quad(
                clipped,
                project,
                u0,
                v_center - half,
                u1,
                v_center + half,
                line_color(line, line_idx),
            );
            stats.code_strips += 1;
        }
    }
}


pub fn estimate_face_font_size(node: &FileNode, face_w: f32, face_h: f32) -> f32 {
    let actual_total = node.total_lines.max(1) as usize;
    let total = actual_total.clamp(1, MAX_GRID_LINES);
    let max_cols = (node.max_line_cols as usize).max(16);
    let content = Rect::from_min_size(Pos2::ZERO, Vec2::new(face_w, face_h));
    let plan = plan_grid(content, total, max_cols);
    let cols = plan.cols.max(1);
    let col_w_px = face_w / cols as f32;
    let line_h_px = face_h / plan.rows_per_col.max(1) as f32;
    let digits = digit_count(total);
    let text_cols = (max_cols as f32).clamp(20.0, 120.0);
    let chars = text_cols + digits as f32 + 1.0 + 0.5;
    let char_w = col_w_px / chars.max(1.0);
    (line_h_px * 0.82).min(char_w / FONT_CHAR_RATIO)
}

pub fn draw_code_grid_3d<F>(
    painter: &Painter, bounds: Rect, node: &FileNode, lines: &[String],
    face_w: f32, face_h: f32, project: F, stats: &mut DrawStats,
) where F: Fn(f32, f32) -> Option<Pos2> {
    if face_w <= 1.0 || face_h <= 1.0 {
        return;
    }
    let clip = painter.clip_rect().intersect(bounds);
    if !clip.is_positive() {
        return;
    }
    let clipped = painter.with_clip_rect(clip);
    let actual_total = (node.total_lines as usize).max(lines.len());
    let total = actual_total.clamp(1, MAX_GRID_LINES);
    let max_cols = (node.max_line_cols as usize).max(16);
    let content = Rect::from_min_size(Pos2::ZERO, Vec2::new(face_w, face_h));
    let plan = plan_grid(content, total, max_cols);
    let cols = plan.cols.max(1);
    let rows_per_col = plan.rows_per_col.max(1);
    let col_w_px = face_w / cols as f32;
    let line_h_px = face_h / rows_per_col as f32;
    for col in 0..cols {
        let u0 = col as f32 / cols as f32;
        let u1 = (col + 1) as f32 / cols as f32;
        let fill = if col % 2 == 0 {
            Color32::from_rgba_unmultiplied(0x1B, 0x1E, 0x27, 108)
        } else {
            Color32::from_rgba_unmultiplied(0x16, 0x19, 0x21, 108)
        };
        draw_projected_quad(&clipped, &project, u0, 0.0, u1, 1.0, fill);
        if col > 0 {
            draw_projected_line(
                &clipped,
                &project,
                u0,
                0.0,
                u0,
                1.0,
                Stroke::new(1.0_f32, COL_DIVIDER),
            );
        }
    }
    let digits = digit_count(total);
    let text_cols = (max_cols as f32).clamp(20.0, 120.0);
    let chars = text_cols + digits as f32 + 1.0 + 0.5;
    let char_w = col_w_px / chars.max(1.0);
    let font_size = (line_h_px * 0.82).min(char_w / FONT_CHAR_RATIO);
    if line_h_px >= 4.2 && font_size >= 4.0 {
        draw_text_surface(
            &clipped,
            &project,
            cols,
            rows_per_col,
            total,
            lines,
            digits,
            chars,
            col_w_px,
            font_size,
            line_h_px,
            stats,
        );
    } else {
        draw_strip_surface(
            &clipped,
            &project,
            cols,
            rows_per_col,
            total,
            lines,
            max_cols,
            face_h,
            col_w_px,
            stats,
        );
    }
}
