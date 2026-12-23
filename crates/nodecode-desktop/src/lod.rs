use crate::ffi::FileNode;
use egui::epaint::TextShape;
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Vec2};

pub const FONT_CHAR_RATIO: f32 = 0.60;
pub const MIN_VISIBLE_PX: f32 = 3.0;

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

fn draw_text(
    painter: &Painter,
    target_rect: Rect,
    content: Rect,
    lines: &[String],
    rows: f32,
    line_h: f32,
    stats: &mut DrawStats,
) {
    if lines.is_empty() || content.width() <= 0.5 || line_h <= 0.0 {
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
    let font_size = (line_h * 0.84).max(0.5);
    let char_w = font_size * FONT_CHAR_RATIO;
    let font = FontId::monospace(font_size);
    let num_font = FontId::monospace((font_size * 0.86).max(0.5));
    let digits = (rows.max(1.0).ceil() as u64).to_string().len();
    let gutter_cols = digits as f32 + 1.2;
    let gutter_px = gutter_cols * char_w;
    let text_x = content.min.x + gutter_px;
    let num_x = text_x - char_w * 0.6;
    let max_chars = (((content.max.x - text_x).max(0.0) / char_w.max(0.01)).floor() as usize)
        .max(0);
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
            Color32::from_rgb(0x4E, 0x53, 0x62),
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

pub fn draw_placeholder(painter: &Painter, rect: Rect, selected: bool) {
    let clip = painter.clip_rect().intersect(rect);
    if !clip.is_positive() {
        return;
    }
    let fill = if selected {
        Color32::from_rgb(0x3A, 0x40, 0x56)
    } else {
        Color32::from_rgb(0x25, 0x29, 0x36)
    };
    painter.with_clip_rect(clip).rect_filled(rect, 0.0, fill);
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
    if target_rect.width() < MIN_VISIBLE_PX || target_rect.height() < MIN_VISIBLE_PX {
        draw_placeholder(painter, target_rect, false);
        return;
    }
    if content.width() <= 0.5 || content.height() <= 0.5 || line_h <= 0.0 {
        return;
    }
    let rows = rows_for(node, lines) as f32;
    draw_text(painter, target_rect, content, lines, rows, line_h, stats);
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
    if approx_w < MIN_VISIBLE_PX || approx_h < MIN_VISIBLE_PX {
        draw_placeholder(painter, bounds, false);
        return;
    }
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
    let u0 = project(0.0, 0.5);
    let u1 = project(1.0, 0.5);
    let v0 = project(0.5, 0.0);
    let v1 = project(0.5, 1.0);
    let face_w = match (u0, u1) {
        (Some(a), Some(b)) => (b - a).length(),
        _ => approx_w,
    }
    .max(1.0);
    let face_h = match (v0, v1) {
        (Some(a), Some(b)) => (b - a).length(),
        _ => approx_h,
    }
    .max(1.0);
    let line_h = face_h / rows.max(1.0);
    let digits = (rows.max(1.0).ceil() as u64).to_string().len() as f32;
    let gutter_cols = digits + 1.4;
    let char_w = face_w / (cols + gutter_cols).max(1.0);
    let gutter_frac = (gutter_cols * char_w / face_w).clamp(0.0, 1.0);
    let font_size = (line_h * 0.84).min(char_w / FONT_CHAR_RATIO).max(0.5);
    let font = FontId::monospace(font_size);
    let num_font = FontId::monospace((font_size * 0.86).max(0.5));
    let max_chars = cols.max(1.0) as usize;
    for (i, line) in lines.iter().enumerate() {
        let v = (i as f32 + 0.5) / rows.max(1.0);
        if let (Some(num_pos), Some(dir_pos)) = (
            project(gutter_frac * 0.88, v),
            project((gutter_frac * 0.88 + 0.04).min(1.0), v),
        ) {
            let d = dir_pos - num_pos;
            let angle = d.y.atan2(d.x);
            draw_surface_text(
                &clipped,
                num_pos,
                angle,
                format!("{}", i + 1),
                num_font.clone(),
                Color32::from_rgb(0x55, 0x5A, 0x68),
            );
        }
        if let (Some(origin), Some(dir_pos)) = (
            project(gutter_frac, v),
            project((gutter_frac + 0.04).min(1.0), v),
        ) {
            let d = dir_pos - origin;
            let angle = d.y.atan2(d.x);
            let visible: String = line.chars().take(max_chars).collect();
            if !visible.trim().is_empty() {
                draw_surface_text(
                    &clipped,
                    origin,
                    angle,
                    visible,
                    font.clone(),
                    syntax_color(line),
                );
                stats.text_lines += 1;
            }
        }
    }
}
