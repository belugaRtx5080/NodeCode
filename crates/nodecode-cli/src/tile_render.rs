use crate::ffi::FileNode;
use crate::theme::{ACCENT, TEXT};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};

const DIR_BG: Color = Color::Rgb(0x16, 0x18, 0x1D);
const DIR_BORDER: Color = Color::Rgb(0x3A, 0x40, 0x4E);
const DIR_TITLE: Color = Color::Rgb(0xD6, 0xDA, 0xE6);
const FILE_BG: Color = Color::Rgb(0x19, 0x1B, 0x22);
const FILE_BORDER: Color = Color::Rgb(0x26, 0x29, 0x33);
const DEFAULT_TINT: Color = Color::Rgb(0x8A, 0x92, 0xA4);

pub fn default_tint() -> Color {
    DEFAULT_TINT
}

pub fn language_tint(name: &str) -> Color {
    match name {
        "C" => Color::Rgb(0x7C, 0x93, 0xAA),
        "C++" => Color::Rgb(0x93, 0x88, 0xAE),
        "Rust" => Color::Rgb(0xAE, 0x84, 0x74),
        "Python" => Color::Rgb(0x82, 0xA0, 0x92),
        "JavaScript" => Color::Rgb(0xAC, 0x9E, 0x72),
        "TypeScript" => Color::Rgb(0x7C, 0x93, 0xAA),
        "Shader" => Color::Rgb(0x78, 0xA2, 0xA5),
        "Shell" => Color::Rgb(0x8A, 0x9B, 0x84),
        "Config" | "Text" => Color::Rgb(0x9A, 0x9F, 0xAB),
        _ => DEFAULT_TINT,
    }
}

pub fn ascii_label(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_ascii_graphic() || c == ' ' { c } else { '?' })
        .collect()
}

fn put_cell(buf: &mut Buffer, clip: Rect, x: u16, y: u16, ch: char, style: Style) {
    if x < clip.x || x >= clip.right() || y < clip.y || y >= clip.bottom() {
        return;
    }
    if let Some(cell) = buf.cell_mut((x, y)) {
        cell.set_char(ch);
        cell.set_style(style);
    }
}

pub fn fill_rect(buf: &mut Buffer, clip: Rect, rect: Rect, ch: char, style: Style) {
    let area = rect.intersection(clip);
    for y in area.y..area.bottom() {
        for x in area.x..area.right() {
            if let Some(cell) = buf.cell_mut((x, y)) {
                cell.set_char(ch);
                cell.set_style(style);
            }
        }
    }
}

fn draw_top_label(
    buf: &mut Buffer,
    clip: Rect,
    area: Rect,
    label: &str,
    style: Style,
) {
    if area.width < 4 || label.is_empty() {
        return;
    }
    let clean = ascii_label(label);
    let avail = (area.width - 2) as usize;
    for (i, ch) in clean.chars().take(avail).enumerate() {
        put_cell(buf, clip, area.x + 1 + i as u16, area.y, ch, style);
    }
}

pub fn draw_dir_box(
    buf: &mut Buffer,
    clip: Rect,
    rect: Rect,
    label: &str,
    selected: bool,
) -> Option<Rect> {
    let area = rect.intersection(clip);
    if area.width == 0 || area.height == 0 {
        return None;
    }
    fill_rect(
        buf,
        clip,
        area,
        ' ',
        Style::default().fg(DIR_BORDER).bg(DIR_BG),
    );
    if area.width < 2 || area.height < 2 {
        return None;
    }
    let x0 = area.x;
    let y0 = area.y;
    let x1 = area.right() - 1;
    let y1 = area.bottom() - 1;
    let edge_style = Style::default().fg(DIR_BORDER).bg(DIR_BG);
    let top_style = if selected {
        Style::default().fg(TEXT).bg(ACCENT)
    } else {
        Style::default().fg(DIR_BORDER).bg(DIR_BG)
    };
    put_cell(buf, clip, x0, y0, '┌', top_style);
    put_cell(buf, clip, x1, y0, '┐', top_style);
    put_cell(buf, clip, x0, y1, '└', edge_style);
    put_cell(buf, clip, x1, y1, '┘', edge_style);
    for x in x0 + 1..x1 {
        put_cell(buf, clip, x, y0, '─', top_style);
        put_cell(buf, clip, x, y1, '─', edge_style);
    }
    for y in y0 + 1..y1 {
        put_cell(buf, clip, x0, y, '│', edge_style);
        put_cell(buf, clip, x1, y, '│', edge_style);
    }
    let title_style = if selected {
        Style::default().fg(TEXT).bg(ACCENT)
    } else {
        Style::default().fg(DIR_TITLE).bg(DIR_BG)
    };
    draw_top_label(buf, clip, area, label, title_style);
    if area.width >= 3 && area.height >= 3 {
        Some(Rect::new(x0 + 1, y0 + 1, area.width - 2, area.height - 2))
    } else {
        None
    }
}

fn source_line_style(line: &str, bg: Color) -> Style {
    let trimmed = line.trim_start();
    let color = if trimmed.starts_with("//")
        || trimmed.starts_with('#')
        || trimmed.starts_with("/*")
        || trimmed.starts_with('*')
        || trimmed.starts_with("--")
    {
        Color::Rgb(0x6E, 0x74, 0x84)
    } else if trimmed.starts_with("\"") || trimmed.starts_with('\'') {
        Color::Rgb(0xA1, 0xA8, 0x9E)
    } else if trimmed.starts_with("fn ")
        || trimmed.starts_with("pub ")
        || trimmed.starts_with("struct ")
        || trimmed.starts_with("enum ")
        || trimmed.starts_with("impl ")
        || trimmed.starts_with("void ")
        || trimmed.starts_with("int ")
        || trimmed.starts_with("const ")
        || trimmed.starts_with("static ")
    {
        Color::Rgb(0x9C, 0xAB, 0xC4)
    } else {
        Color::Rgb(0xC6, 0xCB, 0xD8)
    };
    Style::default().fg(color).bg(bg)
}

fn draw_file_content(
    buf: &mut Buffer,
    clip: Rect,
    inner: Rect,
    node: &FileNode,
    lines: &[String],
    tint: Color,
    selected: bool,
    zoom: f32,
) {
    let w = inner.width as usize;
    let h = inner.height as usize;
    if w == 0 || h == 0 {
        return;
    }
    let bg = if selected {
        Color::Rgb(0x22, 0x25, 0x2E)
    } else {
        FILE_BG
    };
    let blank_style = Style::default().fg(tint).bg(bg);
    let zoomed = (zoom >= 1.8 || selected) && h >= 4 && w >= 14 && !lines.is_empty();
    if zoomed {
        for row in 0..h {
            let y = inner.y + row as u16;
            fill_rect(
                buf,
                clip,
                Rect::new(inner.x, y, inner.width, 1),
                ' ',
                blank_style,
            );
            if let Some(line) = lines.get(row) {
                let clean = ascii_label(line.trim_end());
                let style = source_line_style(line, bg);
                for (i, ch) in clean.chars().take(w).enumerate() {
                    put_cell(buf, clip, inner.x + i as u16, y, ch, style);
                }
            }
        }
        return;
    }
    let total = (node.code_lines + node.comment_lines + node.blank_lines).max(1) as f32;
    let code_ratio = node.code_lines as f32 / total;
    let max_cols = (node.max_line_cols as f32).clamp(16.0, 120.0);
    let base_frac = (0.25 + 0.55 * (max_cols / 120.0)) * (0.55 + 0.45 * code_ratio);
    let hair_style = Style::default().fg(tint).bg(bg);
    for row in 0..h {
        let y = inner.y + row as u16;
        fill_rect(
            buf,
            clip,
            Rect::new(inner.x, y, inner.width, 1),
            ' ',
            blank_style,
        );
        let indent = if row % 4 == 0 && w > 4 { 1 } else { 0 };
        let avail = w.saturating_sub(indent);
        if avail == 0 {
            continue;
        }
        let jitter = (row % 5) as f32 * 0.03;
        let frac = (base_frac - jitter).clamp(0.18, 0.92);
        let len = ((avail as f32 * frac).round() as usize).max(1).min(avail);
        for i in 0..len {
            put_cell(
                buf,
                clip,
                inner.x + indent as u16 + i as u16,
                y,
                '─',
                hair_style,
            );
        }
    }
}

pub fn draw_file_tile(
    buf: &mut Buffer,
    clip: Rect,
    rect: Rect,
    header: &str,
    tint: Color,
    selected: bool,
    zoom: f32,
    node: &FileNode,
    lines: &[String],
) {
    let area = rect.intersection(clip);
    if area.width == 0 || area.height == 0 {
        return;
    }
    let bg = if selected {
        Color::Rgb(0x22, 0x25, 0x2E)
    } else {
        FILE_BG
    };
    fill_rect(
        buf,
        clip,
        area,
        ' ',
        Style::default().fg(tint).bg(bg),
    );
    if area.width < 2 || area.height < 2 {
        return;
    }
    let x0 = area.x;
    let y0 = area.y;
    let x1 = area.right() - 1;
    let y1 = area.bottom() - 1;
    let border = if selected { TEXT } else { FILE_BORDER };
    let edge_style = Style::default().fg(border).bg(bg);
    let top_style = Style::default().fg(if selected { TEXT } else { tint }).bg(bg);
    put_cell(buf, clip, x0, y0, '┌', top_style);
    put_cell(buf, clip, x1, y0, '┐', top_style);
    put_cell(buf, clip, x0, y1, '└', edge_style);
    put_cell(buf, clip, x1, y1, '┘', edge_style);
    for x in x0 + 1..x1 {
        put_cell(buf, clip, x, y0, '─', top_style);
        put_cell(buf, clip, x, y1, '─', edge_style);
    }
    for y in y0 + 1..y1 {
        put_cell(buf, clip, x0, y, '│', edge_style);
        put_cell(buf, clip, x1, y, '│', edge_style);
    }
    let header_style = Style::default().fg(if selected { TEXT } else { tint }).bg(bg);
    draw_top_label(buf, clip, area, header, header_style);
    if area.width >= 3 && area.height >= 3 {
        let inner = Rect::new(x0 + 1, y0 + 1, area.width - 2, area.height - 2);
        draw_file_content(buf, clip, inner, node, lines, tint, selected, zoom);
    }
}
