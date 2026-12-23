use crate::ffi::FileNode;
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, Vec2};

pub const STRIP_LINE_THRESHOLD: f32 = 7.0;
pub const FONT_CHAR_RATIO: f32 = 0.60;

#[derive(Default, Clone, Copy)]
pub struct DrawStats {
    pub code_strips: usize,
    pub text_lines: usize,
}

fn is_comment_line(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with("//")
        || t.starts_with('#')
        || t.starts_with("/*")
        || t.starts_with('*')
        || t.starts_with("--")
}

const KEYWORD_PREFIXES: [&str; 16] = [
    "fn ", "pub ", "struct ", "enum ", "impl ", "trait ", "typedef ", "static ",
    "const ", "void ", "int ", "char ", "def ", "class ", "#include", "#define",
];
const IMPORT_PREFIXES: [&str; 5] = ["use ", "import ", "from ", "let ", "return "];

fn syntax_color(line: &str) -> Color32 {
    let t = line.trim_start();
    if is_comment_line(line) {
        Color32::from_rgb(0x6A, 0x70, 0x80)
    } else if KEYWORD_PREFIXES.iter().any(|k| t.starts_with(k)) {
        Color32::from_rgb(0x9C, 0xAD, 0xC8)
    } else if IMPORT_PREFIXES.iter().any(|k| t.starts_with(k)) {
        Color32::from_rgb(0x86, 0x93, 0xA8)
    } else if t.starts_with('"') || t.starts_with('\'') {
        Color32::from_rgb(0xA3, 0xA8, 0x9A)
    } else {
        Color32::from_rgb(0xC2, 0xC7, 0xD2)
    }
}

fn strip_color(line: &str) -> Color32 {
    if is_comment_line(line) {
        Color32::from_rgb(0x8E, 0x94, 0xA6)
    } else {
        Color32::from_rgb(0xE2, 0xE5, 0xEC)
    }
}

fn indent_cols(line: &str) -> usize {
    let mut cols = 0usize;
    for ch in line.chars() {
        match ch {
            ' ' => cols += 1,
            '\t' => cols += 4,
            _ => break,
        }
    }
    cols
}

pub fn rows_for(node: &FileNode, lines: &[String]) -> usize {
    let recorded = node.total_lines as usize;
    if recorded > 0 {
        recorded
    } else {
        lines.len().max(1)
    }
}

pub fn cols_for(node: &FileNode, lines: &[String]) -> usize {
    let recorded = node.max_line_cols as usize;
    let actual = lines
        .iter()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(0);
    recorded.max(actual).max(1)
}

fn draw_strips(
    painter: &Painter,
    content: Rect,
    lines: &[String],
    line_h: f32,
    cols: f32,
    stats: &mut DrawStats,
) {
    if lines.is_empty() || content.width() <= 0.5 {
        return;
    }
    let clip = painter.clip_rect().intersect(content);
    if !clip.is_positive() {
        return;
    }
    let clipped = painter.with_clip_rect(clip);
    let max_cols = cols.max(1.0);
    let char_w = content.width() / max_cols;
    let row_step = if line_h < 1.0 {
        (1.0 / line_h.max(0.001)).ceil() as usize
    } else {
        1
    }
    .max(1);
    let bar_h = line_h.clamp(1.0, 2.0);
    let mut i = 0usize;
    while i < lines.len() {
        let line = &lines[i];
        let total_cols = line.chars().count();
        if total_cols > 0 {
            let y = content.min.y + i as f32 * line_h;
            if y >= content.max.y {
                break;
            }
            let indent = indent_cols(line);
            let x0 = (content.min.x + indent as f32 * char_w).clamp(content.min.x, content.max.x);
            let x1 = (content.min.x + total_cols as f32 * char_w).clamp(content.min.x, content.max.x);
            if x1 > x0 + 0.05 {
                let h = bar_h.min((content.max.y - y).max(0.5));
                clipped.rect_filled(
                    Rect::from_min_size(Pos2::new(x0, y), Vec2::new((x1 - x0).max(0.5), h)),
                    0.0,
                    strip_color(line),
                );
                stats.code_strips += 1;
            }
        }
        i += row_step;
    }
}

fn draw_text(
    painter: &Painter,
    target_rect: Rect,
    content: Rect,
    lines: &[String],
    rows: f32,
    line_h: f32,
    stats: &mut DrawStats,
) {
    if lines.is_empty() || content.width() <= 0.5 {
        return;
    }
    let clip = painter
        .clip_rect()
        .intersect(target_rect)
        .intersect(content);
    if !clip.is_positive() {
        return;
    }
    let clipped = painter.with_clip_rect(clip);
    let gutter_w = 36.0_f32;
    let font_size = (line_h * 0.82).clamp(7.0, 18.0);
    let char_w = font_size * FONT_CHAR_RATIO;
    let font = FontId::monospace(font_size);
    let num_font = FontId::monospace((font_size * 0.86).max(7.0));
    let text_x = content.min.x + gutter_w;
    let num_x = content.min.x + gutter_w - 4.0;
    let max_chars = (((content.max.x - text_x).max(0.0) / char_w.max(0.1)).floor() as usize)
        .max(0);
    let digits = (rows.max(1.0).ceil() as u64).to_string().len();
    for (i, line) in lines.iter().enumerate() {
        let y = content.min.y + i as f32 * line_h;
        if y >= content.max.y {
            break;
        }
        let center_y = y + line_h * 0.5;
        let label = format!("{:>width$}", i + 1, width = digits);
        clipped.text(
            Pos2::new(num_x, center_y),
            Align2::RIGHT_CENTER,
            label,
            num_font.clone(),
            Color32::from_rgb(0x52, 0x57, 0x66),
        );
        if max_chars > 0 {
            let visible: String = line.chars().take(max_chars).collect();
            if !visible.trim().is_empty() {
                clipped.text(
                    Pos2::new(text_x, center_y),
                    Align2::LEFT_CENTER,
                    visible,
                    font.clone(),
                    syntax_color(line),
                );
                stats.text_lines += 1;
            }
        }
    }
}

pub fn draw_code_rect(
    painter: &Painter,
    target_rect: Rect,
    content: Rect,
    node: &FileNode,
    lines: &[String],
    line_h: f32,
    stats: &mut DrawStats,
) {
    if content.width() <= 0.5 || content.height() <= 0.5 || line_h <= 0.0 {
        return;
    }
    let rows = rows_for(node, lines) as f32;
    let cols = cols_for(node, lines) as f32;
    if line_h < STRIP_LINE_THRESHOLD {
        draw_strips(painter, content, lines, line_h, cols, stats);
    } else {
        draw_text(painter, target_rect, content, lines, rows, line_h, stats);
    }
}

pub fn draw_code_quad<F>(
    painter: &Painter,
    bounds: Rect,
    node: &FileNode,
    lines: &[String],
    approx_w: f32,
    approx_h: f32,
    project: F,
    stats: &mut DrawStats,
) where
    F: Fn(f32, f32) -> Option<Pos2>,
{
    if lines.is_empty() || approx_w <= 0.5 || approx_h <= 0.5 {
        return;
    }
    let clip = painter.clip_rect().intersect(bounds);
    if !clip.is_positive() {
        return;
    }
    let clipped = painter.with_clip_rect(clip);
    let rows = rows_for(node, lines) as f32;
    let cols = cols_for(node, lines) as f32;
    let line_h = approx_h / rows.max(1.0);
    if line_h < STRIP_LINE_THRESHOLD {
        let char_w = approx_w / cols.max(1.0);
        let row_step = if line_h < 1.0 {
            (1.0 / line_h.max(0.001)).ceil() as usize
        } else {
            1
        }
        .max(1);
        let stroke_w = if line_h >= 3.0 { 2.0_f32 } else { 1.0_f32 };
        let mut i = 0usize;
        while i < lines.len() {
            let line = &lines[i];
            let total_cols = line.chars().count();
            if total_cols > 0 {
                let indent = indent_cols(line);
                let u0 = (indent as f32 * char_w / approx_w).clamp(0.0, 1.0);
                let u1 = (total_cols as f32 * char_w / approx_w).clamp(0.0, 1.0);
                let v = (i as f32 + 0.5) / rows;
                if u1 > u0 {
                    if let (Some(p0), Some(p1)) = (project(u0, v), project(u1, v)) {
                        clipped.line_segment([p0, p1], Stroke::new(stroke_w, strip_color(line)));
                        stats.code_strips += 1;
                    }
                }
            }
            i += row_step;
        }
    } else {
        let digits = (rows.max(1.0).ceil() as u64).to_string().len() as f32;
        let gutter_cols = digits + 1.4;
        let char_w = approx_w / (cols + gutter_cols).max(1.0);
        let gutter_frac = (gutter_cols * char_w / approx_w).clamp(0.0, 1.0);
        let font_size = (line_h * 0.78).min(char_w / FONT_CHAR_RATIO).max(1.0);
        let font = FontId::monospace(font_size);
        let num_font = FontId::monospace((font_size * 0.86).max(1.0));
        let max_chars = cols.max(1.0) as usize;
        for (i, line) in lines.iter().enumerate() {
            let v = (i as f32 + 0.5) / rows;
            if let Some(num_pos) = project(gutter_frac * 0.9, v) {
                clipped.text(
                    num_pos,
                    Align2::RIGHT_CENTER,
                    format!("{}", i + 1),
                    num_font.clone(),
                    Color32::from_rgb(0x55, 0x5A, 0x68),
                );
            }
            if let Some(origin) = project(gutter_frac, v) {
                let visible: String = line.chars().take(max_chars).collect();
                if !visible.trim().is_empty() {
                    clipped.text(
                        origin,
                        Align2::LEFT_CENTER,
                        visible,
                        font.clone(),
                        syntax_color(line),
                    );
                    stats.text_lines += 1;
                }
            }
        }
    }
}
