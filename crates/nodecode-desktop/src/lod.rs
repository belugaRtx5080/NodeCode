use egui::Color32;

pub const FONT_CHAR_RATIO: f32 = 0.60;
pub const MIN_VISIBLE_PX: f32 = 3.0;
pub const MAX_FRAME_PRIMITIVES: usize = 12_000;

#[derive(Clone, Copy)]
pub struct DrawStats {
    pub code_strips: usize,
    pub text_lines: usize,
    pub primitives: usize,
    pub limit: usize,
}

impl Default for DrawStats {
    fn default() -> Self {
        Self {
            code_strips: 0,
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
