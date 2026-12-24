use egui::{Color32, Painter, Rect};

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

pub fn syntax_color(line: &str) -> Color32 {
    let t = line.trim_start();
    if is_comment_line(line) {
        Color32::from_rgb(0x6A, 0x70, 0x80)
    } else if KEYWORD_PREFIXES.iter().any(|k| t.starts_with(k)) {
        Color32::from_rgb(0x9C, 0xAD, 0xC8)
    } else if IMPORT_PREFIXES.iter().any(|k| t.starts_with(k)) {
        Color32::from_rgb(0x86, 0x93, 0xA8)
    } else if t.starts_with('"') || t.starts_with('\'') {
        Color32::from_rgb(0xA1, 0xA8, 0x9E)
    } else {
        Color32::from_rgb(0xC6, 0xCB, 0xD8)
    }
}

pub fn draw_placeholder(painter: &Painter, rect: Rect, selected: bool) {
    let clip = painter.clip_rect().intersect(rect);
    if !clip.is_positive() {
        return;
    }
    let fill = if selected {
        Color32::from_rgb(0x32, 0x36, 0x44)
    } else {
        Color32::from_rgb(0x20, 0x23, 0x2B)
    };
    painter.with_clip_rect(clip).rect_filled(rect, 0.0, fill);
}
