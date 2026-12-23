use egui::{Align2, Color32, FontId, Painter, Pos2, Rect};

pub const MICRO_FONT_THRESHOLD: f32 = 6.5;
pub const WORLD_FONT_SIZE: f32 = 3.6;
pub const WORLD_LINE_HEIGHT: f32 = 4.5;
pub const WORLD_CHAR_WIDTH: f32 = 2.16;

pub fn micro_font_size(zoom: f32) -> f32 {
    zoom * WORLD_FONT_SIZE
}

fn is_comment_line(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with("//")
        || t.starts_with('#')
        || t.starts_with("/*")
        || t.starts_with('*')
        || t.starts_with("--")
}

fn syntax_color(line: &str) -> Color32 {
    let t = line.trim_start();
    if is_comment_line(line) {
        Color32::from_rgb(0x66, 0x6C, 0x7C)
    } else if t.starts_with("fn ")
        || t.starts_with("pub ")
        || t.starts_with("struct ")
        || t.starts_with("enum ")
        || t.starts_with("impl ")
        || t.starts_with("trait ")
        || t.starts_with("typedef ")
        || t.starts_with("static ")
        || t.starts_with("const ")
        || t.starts_with("void ")
        || t.starts_with("int ")
        || t.starts_with("char ")
        || t.starts_with("def ")
        || t.starts_with("class ")
        || t.starts_with("#include")
        || t.starts_with("#define")
    {
        Color32::from_rgb(0x9C, 0xAD, 0xC8)
    } else if t.starts_with("use ")
        || t.starts_with("import ")
        || t.starts_with("from ")
        || t.starts_with("let ")
        || t.starts_with("return ")
    {
        Color32::from_rgb(0x86, 0x93, 0xA8)
    } else {
        Color32::from_rgb(0xC2, 0xC7, 0xD2)
    }
}

pub fn draw_macro_strips(painter: &Painter, content: Rect, lines: &[String], zoom: f32) {
    if content.width() < 1.0 || content.height() < 1.0 || lines.is_empty() {
        return;
    }
    let (pitch, bar_h) = if content.height() >= 54.0 {
        (3.0_f32, 2.0_f32)
    } else {
        (2.0_f32, 1.0_f32)
    };
    let max_rows = (((content.height() - bar_h).max(0.0)) / pitch).floor() as usize + 1;
    if max_rows == 0 {
        return;
    }
    let rows = &lines[..lines.len().min(max_rows)];
    let max_cols = rows
        .iter()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(1)
        .max(12);
    let char_w = (content.width() / max_cols as f32)
        .min((WORLD_CHAR_WIDTH * zoom).max(0.5))
        .max(0.2);
    let clip = painter.clip_rect().intersect(content);
    if !clip.is_positive() {
        return;
    }
    let clipped = painter.with_clip_rect(clip);
    for (i, line) in rows.iter().enumerate() {
        let total_cols = line.chars().count();
        if total_cols == 0 {
            continue;
        }
        let indent = line
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .count();
        let y = content.min.y + i as f32 * pitch;
        if y + bar_h > content.max.y + 0.01 {
            break;
        }
        let x0 = content.min.x + indent as f32 * char_w;
        if x0 >= content.max.x - 0.5 {
            continue;
        }
        let x1 = (content.min.x + total_cols as f32 * char_w).min(content.max.x);
        let w = (x1 - x0).max(1.0).min(content.max.x - x0);
        let color = if is_comment_line(line) {
            Color32::from_rgb(0x5E, 0x64, 0x74)
        } else {
            Color32::from_rgb(0xC4, 0xC9, 0xD4)
        };
        clipped.rect_filled(
            Rect::from_min_size(Pos2::new(x0, y), egui::vec2(w, bar_h)),
            0.0,
            color,
        );
    }
}

pub fn draw_micro_code(painter: &Painter, content: Rect, lines: &[String], zoom: f32) {
    if content.width() < 20.0 || content.height() < 2.0 || lines.is_empty() {
        return;
    }
    let font_size = micro_font_size(zoom);
    let line_h = zoom * WORLD_LINE_HEIGHT;
    let char_w = zoom * WORLD_CHAR_WIDTH;
    if font_size < MICRO_FONT_THRESHOLD || line_h <= 0.1 || char_w <= 0.05 {
        return;
    }
    let gutter_w = char_w * 4.2;
    let text_x = content.min.x + gutter_w + char_w * 0.3;
    let avail_w = content.max.x - text_x;
    if avail_w <= 1.0 {
        return;
    }
    let max_chars = ((avail_w / char_w).floor() as usize).max(1);
    let clip = painter.clip_rect().intersect(content);
    if !clip.is_positive() {
        return;
    }
    let clipped = painter.with_clip_rect(clip);
    let text_font = FontId::monospace(font_size);
    let num_font = FontId::monospace(font_size * 0.88);
    let mut y = content.min.y + (line_h - font_size).max(0.0) * 0.5;
    for (idx, line) in lines.iter().enumerate() {
        if y >= content.max.y {
            break;
        }
        let num_text = (idx + 1).to_string();
        clipped.text(
            Pos2::new(content.min.x + gutter_w, y),
            Align2::RIGHT_TOP,
            num_text,
            num_font.clone(),
            Color32::from_rgb(0x55, 0x5A, 0x68),
        );
        let visible: String = line.chars().take(max_chars).collect();
        if !visible.trim().is_empty() {
            clipped.text(
                Pos2::new(text_x, y),
                Align2::LEFT_TOP,
                visible,
                text_font.clone(),
                syntax_color(line),
            );
        }
        y += line_h;
    }
}
