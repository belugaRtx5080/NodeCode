use crate::codegrid::{digit_count, plan_for_node};
use crate::ffi::FileNode;
use crate::glyph_atlas::glyph_uv;
use crate::gpu_canvas::GpuGlyphInstance;
use egui::{Rect, Vec2};

pub const MAX_GLYPHS_PER_FRAME: usize = 120_000;
const MAX_GRID_LINES: usize = 1024;
const CHAR_RATIO: f32 = 0.60;

pub const TINT_IDENTIFIER: [f32; 4] = [0x8A as f32 / 255.0, 0x94 as f32 / 255.0, 0xA6 as f32 / 255.0, 1.0];
pub const TINT_KEYWORD: [f32; 4] = [0x6E as f32 / 255.0, 0x88 as f32 / 255.0, 0xA8 as f32 / 255.0, 1.0];
pub const TINT_COMMENT: [f32; 4] = [0x58 as f32 / 255.0, 0x60 as f32 / 255.0, 0x70 as f32 / 255.0, 1.0];
pub const TINT_STRING: [f32; 4] = [0x7C as f32 / 255.0, 0x8E as f32 / 255.0, 0x82 as f32 / 255.0, 1.0];

pub struct EmitResult {
    pub glyphs: usize,
    pub lines: usize,
}

fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "fn" | "pub" | "struct" | "enum" | "impl" | "trait" | "typedef" | "static"
            | "const" | "void" | "int" | "char" | "def" | "class" | "import" | "from"
            | "use" | "let" | "return" | "if" | "else" | "for" | "while" | "loop"
            | "match" | "mod" | "self" | "Self" | "mut" | "true" | "false" | "None"
            | "Some" | "Ok" | "Err" | "include" | "define" | "num" | "float"
            | "double" | "bool" | "uint32_t" | "uint64_t" | "usize" | "str" | "String"
            | "new" | "continue" | "break" | "where" | "extern" | "unsafe"
    )
}

fn is_comment_line(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with("//")
        || t.starts_with('#')
        || t.starts_with("/*")
        || t.starts_with('*')
        || t.starts_with("--")
}

fn classify_chars(line: &str, max_chars: usize) -> Vec<[f32; 4]> {
    let chars: Vec<char> = line.chars().take(max_chars).collect();
    let mut colors = vec![TINT_IDENTIFIER; chars.len()];
    if is_comment_line(line) {
        for color in colors.iter_mut() {
            *color = TINT_COMMENT;
        }
        return colors;
    }
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' || c == '\'' {
            let quote = c;
            colors[i] = TINT_STRING;
            i += 1;
            while i < chars.len() {
                let d = chars[i];
                colors[i] = TINT_STRING;
                if d == '\\' && i + 1 < chars.len() {
                    colors[i + 1] = TINT_STRING;
                    i += 2;
                    continue;
                }
                i += 1;
                if d == quote {
                    break;
                }
            }
        } else if is_ident_char(c) {
            let start = i;
            i += 1;
            while i < chars.len() && is_ident_char(chars[i]) {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            if is_keyword(&word) {
                for color in colors.iter_mut().take(i).skip(start) {
                    *color = TINT_KEYWORD;
                }
            }
        } else {
            i += 1;
        }
    }
    colors
}

fn push_glyph(
    rect: Rect,
    inv_w: f32,
    inv_h: f32,
    glyph_size: f32,
    x_px: f32,
    y_px: f32,
    ch: char,
    color: [f32; 4],
    out: &mut Vec<GpuGlyphInstance>,
    budget: &mut usize,
    result: &mut EmitResult,
) -> bool {
    if *budget == 0 {
        return false;
    }
    let (uv_min, uv_max) = glyph_uv(ch);
    out.push(GpuGlyphInstance {
        world_pos: [(x_px - rect.min.x) * inv_w, (y_px - rect.min.y) * inv_h],
        world_size: [glyph_size * inv_w, glyph_size * inv_h],
        uv_min,
        uv_max,
        color,
    });
    *budget -= 1;
    result.glyphs += 1;
    true
}

pub fn emit_tile_glyphs(
    rect: Rect,
    node_rect: Rect,
    node: &FileNode,
    zoom: f32,
    lines: &[String],
    out: &mut Vec<GpuGlyphInstance>,
    budget: &mut usize,
) -> EmitResult {
    let mut result = EmitResult { glyphs: 0, lines: 0 };
    if *budget == 0 || lines.is_empty() || rect.width() <= 1.0 || rect.height() <= 1.0 {
        return result;
    }
    let inset = (2.0 * zoom).max(0.0);
    let content = Rect::from_min_size(
        node_rect.min + Vec2::splat(inset),
        Vec2::new(
            (node_rect.width() - inset * 2.0).max(0.0),
            (node_rect.height() - inset * 2.0).max(0.0),
        ),
    );
    let clip = rect.intersect(content);
    if !clip.is_positive() || content.width() <= 1.0 || content.height() <= 1.0 {
        return result;
    }
    let actual_total = node.total_lines.max(lines.len() as u32) as usize;
    let total = actual_total.clamp(1, MAX_GRID_LINES);
    let plan = plan_for_node(node, content, zoom, total);
    if plan.cols == 0 || plan.rows_per_col == 0 || plan.line_h <= 0.0 || plan.col_w <= 0.0 {
        return result;
    }
    let digits = digit_count(total);
    let text_cols = (node.max_line_cols as f32).clamp(20.0, 120.0);
    let chars = text_cols + digits as f32 + 1.5;
    let char_w = plan.col_w / chars.max(1.0);
    let raw_font = (plan.line_h * 0.82).min(char_w / CHAR_RATIO);
    if !raw_font.is_finite() || raw_font < 0.55 {
        return result;
    }
    let font_size = raw_font.clamp(1.0, 180.0);
    let advance = (font_size * CHAR_RATIO).max(0.1);
    let gutter_w = (digits as f32 + 1.0) * advance;
    let max_chars = (((plan.col_w - gutter_w - 2.0).max(0.0)) / advance)
        .floor()
        .max(0.0) as usize;
    let col_start = (((clip.min.x - content.min.x) / plan.col_w).floor()).max(0.0) as usize;
    let col_end = ((((clip.max.x - content.min.x) / plan.col_w).ceil()) as usize).min(plan.cols);
    let row_start = (((clip.min.y - content.min.y) / plan.line_h).floor()).max(0.0) as usize;
    let row_end = ((((clip.max.y - content.min.y) / plan.line_h).ceil()) as usize)
        .min(plan.rows_per_col);
    let inv_w = 1.0 / rect.width();
    let inv_h = 1.0 / rect.height();
    for col in col_start..col_end {
        let x0 = content.min.x + col as f32 * plan.col_w;
        let text_x = x0 + gutter_w + 2.0;
        let label_start = (text_x - 6.0 - digits as f32 * advance).max(x0 + 2.0);
        for row in row_start..row_end {
            let line_idx = col * plan.rows_per_col + row;
            if line_idx >= total {
                break;
            }
            let Some(text) = lines.get(line_idx) else {
                continue;
            };
            let center_y = content.min.y + (row as f32 + 0.5) * plan.line_h;
            let top_y = center_y - font_size * 0.5;
            if top_y + font_size < clip.min.y || top_y > clip.max.y {
                continue;
            }
            let label = format!("{:>width$}", line_idx + 1, width = digits);
            for (ci, ch) in label.chars().enumerate() {
                if ch == ' ' {
                    continue;
                }
                let gx = label_start + ci as f32 * advance;
                if gx + font_size < clip.min.x || gx > clip.max.x {
                    continue;
                }
                if !push_glyph(
                    rect, inv_w, inv_h, font_size, gx, top_y, ch, TINT_COMMENT, out, budget,
                    &mut result,
                ) {
                    return result;
                }
            }
            if max_chars == 0 || text.trim().is_empty() {
                continue;
            }
            let colors = classify_chars(text, max_chars);
            for (ci, ch) in text.chars().take(max_chars).enumerate() {
                if ch == ' ' || ch == '\t' {
                    continue;
                }
                let gx = text_x + ci as f32 * advance;
                if gx + font_size < clip.min.x || gx > clip.max.x {
                    continue;
                }
                let color = colors.get(ci).copied().unwrap_or(TINT_IDENTIFIER);
                if !push_glyph(
                    rect, inv_w, inv_h, font_size, gx, top_y, ch, color, out, budget, &mut result,
                ) {
                    return result;
                }
            }
            result.lines += 1;
        }
    }
    result
}
