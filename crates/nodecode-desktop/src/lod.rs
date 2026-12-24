use egui::Color32;

pub const FONT_CHAR_RATIO: f32 = 0.60;
pub const MIN_VISIBLE_PX: f32 = 3.0;
pub const MAX_FRAME_PRIMITIVES: usize = 12_000;

#[derive(Clone, Copy)]
pub struct DrawStats {
    pub glyph_quads: usize,
    pub text_lines: usize,
    pub primitives: usize,
    pub limit: usize,
}

impl Default for DrawStats {
    fn default() -> Self {
        Self {
            glyph_quads: 0,
            text_lines: 0,
            primitives: 0,
            limit: MAX_FRAME_PRIMITIVES,
        }
    }
}

impl DrawStats {
    pub fn consume(&mut self, count: usize) -> bool {
        if self.primitives + count > self.limit {
            return false;
        }
        self.primitives += count;
        true
    }

    pub fn exhausted(&self) -> bool {
        self.primitives >= self.limit
    }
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
        Color32::from_rgb(0x58, 0x60, 0x70)
    } else if KEYWORD_PREFIXES.iter().any(|k| t.starts_with(k)) {
        Color32::from_rgb(0x6E, 0x88, 0xA8)
    } else if IMPORT_PREFIXES.iter().any(|k| t.starts_with(k)) {
        Color32::from_rgb(0x6E, 0x88, 0xA8)
    } else if t.starts_with('"') || t.starts_with('\'') {
        Color32::from_rgb(0x7C, 0x8E, 0x82)
    } else {
        Color32::from_rgb(0x8A, 0x94, 0xA6)
    }
}
