use ab_glyph::{point, Font, FontRef, PxScale, ScaleFont};

pub const ATLAS_SIZE: usize = 512;
pub const CELL_SIZE: usize = 12;
pub const ATLAS_COLS: usize = ATLAS_SIZE / CELL_SIZE;
pub const FIRST_CHAR: u8 = 32;
pub const LAST_CHAR: u8 = 126;
const FONT_BYTES: &[u8] = include_bytes!("../assets/Hack-Regular.ttf");

pub struct GlyphAtlas {
    pub pixels: Vec<u8>,
}

impl GlyphAtlas {
    pub fn build() -> Self {
        let mut pixels = vec![0u8; ATLAS_SIZE * ATLAS_SIZE];
        let Ok(font) = FontRef::try_from_slice(FONT_BYTES) else {
            return Self { pixels };
        };
        let scale = PxScale::from(CELL_SIZE as f32);
        let scaled = font.as_scaled(scale);
        let ascent = scaled.ascent();
        let descent = scaled.descent();
        let baseline = ((CELL_SIZE as f32 + ascent + descent) * 0.5)
            .floor()
            .clamp(8.0, CELL_SIZE as f32 - 1.0);
        for code in FIRST_CHAR..=LAST_CHAR {
            let ch = code as char;
            let idx = (code - FIRST_CHAR) as usize;
            let col = idx % ATLAS_COLS;
            let row = idx / ATLAS_COLS;
            let cell_y0 = (row * CELL_SIZE) as i32;
            if cell_y0 >= ATLAS_SIZE as i32 {
                break;
            }
            let cell_x0 = (col * CELL_SIZE) as i32;
            let origin_x = cell_x0 as f32 + 1.0;
            let origin_y = cell_y0 as f32 + baseline;
            let glyph = font
                .glyph_id(ch)
                .with_scale_and_position(scale, point(origin_x, origin_y));
            let Some(outlined) = font.outline_glyph(glyph) else {
                continue;
            };
            let bounds = outlined.px_bounds();
            outlined.draw(|x, y, coverage| {
                let px = bounds.min.x as i32 + x as i32;
                let py = bounds.min.y as i32 + y as i32;
                if px < cell_x0
                    || py < cell_y0
                    || px >= cell_x0 + CELL_SIZE as i32
                    || py >= cell_y0 + CELL_SIZE as i32
                {
                    return;
                }
                let value = (coverage * 255.0).round().clamp(0.0, 255.0) as u8;
                let offset = py as usize * ATLAS_SIZE + px as usize;
                if value > pixels[offset] {
                    pixels[offset] = value;
                }
            });
        }
        Self { pixels }
    }
}

pub fn glyph_uv(ch: char) -> ([f32; 2], [f32; 2]) {
    let code = ch as u32;
    let code = if code >= FIRST_CHAR as u32 && code <= LAST_CHAR as u32 {
        code as u8
    } else if ch.is_whitespace() {
        b' '
    } else {
        b'?'
    };
    let idx = (code - FIRST_CHAR) as usize;
    let col = idx % ATLAS_COLS;
    let row = idx / ATLAS_COLS;
    let inv = 1.0 / ATLAS_SIZE as f32;
    let cell = CELL_SIZE as f32 * inv;
    (
        [col as f32 * cell, row as f32 * cell],
        [(col + 1) as f32 * cell, (row + 1) as f32 * cell],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atlas_contains_printable_ascii() {
        let atlas = GlyphAtlas::build();
        assert_eq!(atlas.pixels.len(), ATLAS_SIZE * ATLAS_SIZE);
        assert_eq!(glyph_uv(' ').0[0], 0.0);
        assert_eq!(glyph_uv('~').1[0] <= 1.0, true);
        for code in FIRST_CHAR..=LAST_CHAR {
            let idx = (code - FIRST_CHAR) as usize;
            let col = idx % ATLAS_COLS;
            let row = idx / ATLAS_COLS;
            let x0 = col * CELL_SIZE;
            let y0 = row * CELL_SIZE;
            let mut ink = 0u32;
            for y in y0..y0 + CELL_SIZE {
                for x in x0..x0 + CELL_SIZE {
                    ink += atlas.pixels[y * ATLAS_SIZE + x] as u32;
                }
            }
            if code != b' ' as u8 {
                assert!(ink > 0, "empty glyph {}", code);
            }
        }
    }
}
