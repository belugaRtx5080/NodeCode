use crate::theme::{ACCENT, TEXT};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};

const DIR_BG: Color = Color::Rgb(0x16, 0x18, 0x1D);
const DIR_BORDER: Color = Color::Rgb(0x3A, 0x40, 0x4E);
const DIR_TITLE: Color = Color::Rgb(0xC4, 0xC9, 0xD6);
const FILE_BG: Color = Color::Rgb(0x0C, 0x0D, 0x10);
const DEFAULT_TINT: Color = Color::Rgb(0x8A, 0x92, 0xA4);

const LANG_TINTS: [Color; 12] = [
    Color::Rgb(0x8A, 0x9A, 0xB4),
    Color::Rgb(0x9B, 0x9F, 0xAB),
    Color::Rgb(0x7F, 0x8F, 0x9E),
    Color::Rgb(0x86, 0x92, 0xA0),
    Color::Rgb(0x94, 0x9B, 0xB2),
    Color::Rgb(0x7E, 0x86, 0x96),
    Color::Rgb(0xA8, 0xAD, 0xB8),
    Color::Rgb(0x73, 0x80, 0x92),
    Color::Rgb(0x8E, 0x96, 0x9F),
    Color::Rgb(0x9A, 0xA0, 0xAE),
    Color::Rgb(0xB0, 0xB3, 0xBC),
    Color::Rgb(0x78, 0x84, 0x9C),
];

#[derive(Clone, Copy)]
pub struct SrcBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub fn default_tint() -> Color {
    DEFAULT_TINT
}

pub fn language_tint(name: &str) -> Color {
    let mut hash: u32 = 2166136261;
    for byte in name.bytes() {
        hash ^= byte as u32;
        hash = hash.wrapping_mul(16777619);
    }
    LANG_TINTS[(hash as usize) % LANG_TINTS.len()]
}

pub fn content_box(x: f32, y: f32, w: f32, h: f32, is_root: bool) -> SrcBox {
    if is_root {
        SrcBox { x, y, w, h }
    } else {
        let header = if h > 18.0 { 14.0 } else { 0.0 };
        SrcBox {
            x,
            y: y + header,
            w,
            h: (h - header).max(0.0),
        }
    }
}

pub fn map_child_rect(
    child_x: f32,
    child_y: f32,
    child_w: f32,
    child_h: f32,
    src: SrcBox,
    dest: Rect,
) -> Option<Rect> {
    if src.w <= 0.0 || src.h <= 0.0 || dest.width == 0 || dest.height == 0 {
        return None;
    }
    let dw = dest.width as f32;
    let dh = dest.height as f32;
    let x0 = dest.x as f32 + ((child_x - src.x) / src.w * dw).round();
    let x1 = dest.x as f32 + ((child_x + child_w - src.x) / src.w * dw).round();
    let y0 = dest.y as f32 + ((child_y - src.y) / src.h * dh).round();
    let y1 = dest.y as f32 + ((child_y + child_h - src.y) / src.h * dh).round();
    let left = x0.max(dest.x as f32).min(dest.right() as f32) as u16;
    let right = x1.max(dest.x as f32).min(dest.right() as f32) as u16;
    let top = y0.max(dest.y as f32).min(dest.bottom() as f32) as u16;
    let bottom = y1.max(dest.y as f32).min(dest.bottom() as f32) as u16;
    if right <= left || bottom <= top {
        return None;
    }
    Some(Rect::new(left, top, right - left, bottom - top))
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
        let ch = if area.width == 1 && area.height == 1 {
            '+'
        } else if area.width == 1 {
            '|'
        } else {
            '-'
        };
        let style = if selected {
            Style::default().fg(TEXT).bg(ACCENT)
        } else {
            Style::default().fg(DIR_BORDER).bg(DIR_BG)
        };
        fill_rect(buf, clip, area, ch, style);
        return None;
    }
    let x0 = area.x;
    let y0 = area.y;
    let x1 = area.right() - 1;
    let y1 = area.bottom() - 1;
    let top_style = if selected {
        Style::default().fg(TEXT).bg(ACCENT)
    } else {
        Style::default().fg(DIR_BORDER).bg(DIR_BG)
    };
    let edge_style = Style::default().fg(DIR_BORDER).bg(DIR_BG);
    for x in x0..=x1 {
        let ch = if x == x0 || x == x1 { '+' } else { '-' };
        put_cell(buf, clip, x, y0, ch, top_style);
        let bottom_ch = if x == x0 || x == x1 { '+' } else { '-' };
        put_cell(buf, clip, x, y1, bottom_ch, edge_style);
    }
    for y in y0 + 1..y1 {
        put_cell(buf, clip, x0, y, '|', edge_style);
        put_cell(buf, clip, x1, y, '|', edge_style);
    }
    if area.width >= 4 && !label.is_empty() {
        let clean = ascii_label(label);
        let avail = (area.width - 2) as usize;
        let title_style = if selected {
            top_style
        } else {
            Style::default().fg(DIR_TITLE).bg(DIR_BG)
        };
        for (i, ch) in clean.chars().take(avail).enumerate() {
            put_cell(buf, clip, x0 + 1 + i as u16, y0, ch, title_style);
        }
    }
    if area.width >= 3 && area.height >= 3 {
        Some(Rect::new(x0 + 1, y0 + 1, area.width - 2, area.height - 2))
    } else {
        None
    }
}

fn shade_char(node_idx: usize, x: u16, y: u16, density: u32) -> char {
    let mut h = (node_idx as u32)
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add((x as u32).wrapping_mul(0x85EB_CA6B))
        .wrapping_add((y as u32).wrapping_mul(0xC2B2_AE35));
    h ^= h >> 13;
    h = h.wrapping_mul(0x5BD1_E995);
    h ^= h >> 15;
    let roll = h % 100;
    if density >= 60 {
        if roll < 42 {
            '#'
        } else if roll < 74 {
            '='
        } else if roll < 92 {
            '-'
        } else {
            ':'
        }
    } else if density >= 25 {
        if roll < 24 {
            '#'
        } else if roll < 56 {
            '='
        } else if roll < 84 {
            '-'
        } else {
            ':'
        }
    } else if roll < 10 {
        '#'
    } else if roll < 30 {
        '='
    } else if roll < 66 {
        '-'
    } else {
        ':'
    }
}

pub fn draw_file_tile(
    buf: &mut Buffer,
    clip: Rect,
    rect: Rect,
    node_idx: usize,
    density: u32,
    tint: Color,
    selected: bool,
) {
    let area = rect.intersection(clip);
    if area.width == 0 || area.height == 0 {
        return;
    }
    let fg = if selected { TEXT } else { tint };
    let bg = if selected { ACCENT } else { FILE_BG };
    let style = Style::default().fg(fg).bg(bg);
    for y in area.y..area.bottom() {
        for x in area.x..area.right() {
            let ch = shade_char(node_idx, x, y, density);
            put_cell(buf, clip, x, y, ch, style);
        }
    }
}
