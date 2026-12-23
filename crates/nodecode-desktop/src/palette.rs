use egui::Color32;

pub fn lang_signature_color(lang_name: &str) -> Color32 {
    match lang_name {
        "C" => Color32::from_rgb(0x3B, 0x6E, 0x9C),
        "C++" => Color32::from_rgb(0x6A, 0x58, 0x9C),
        "Rust" => Color32::from_rgb(0xA8, 0x55, 0x3A),
        "Python" => Color32::from_rgb(0x4B, 0x7A, 0x6B),
        "JavaScript" => Color32::from_rgb(0x9C, 0x82, 0x38),
        "TypeScript" => Color32::from_rgb(0x3A, 0x66, 0x9C),
        "Shader" => Color32::from_rgb(0x36, 0x7A, 0x82),
        "Shell" => Color32::from_rgb(0x58, 0x6E, 0x52),
        "Config" | "Text" | "Other" => Color32::from_rgb(0x46, 0x4B, 0x5C),
        _ => Color32::from_rgb(0x46, 0x4B, 0x5C),
    }
}

pub fn mix_color(base: (u8, u8, u8), tint: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (base.0 as f32 * (1.0 - t) + tint.r() as f32 * t).round() as u8,
        (base.1 as f32 * (1.0 - t) + tint.g() as f32 * t).round() as u8,
        (base.2 as f32 * (1.0 - t) + tint.b() as f32 * t).round() as u8,
    )
}

pub fn lang_palette(lang_name: &str, selected: bool, hovered: bool) -> (Color32, Color32) {
    let sig = lang_signature_color(lang_name);
    let base = if selected {
        (0x1D, 0x1F, 0x26)
    } else if hovered {
        (0x19, 0x1B, 0x21)
    } else {
        (0x14, 0x15, 0x1A)
    };
    let tint = if selected {
        0.28
    } else if hovered {
        0.19
    } else {
        0.11
    };
    let fill = mix_color(base, sig, tint);
    let stroke = if selected {
        mix_color((0x6E, 0x74, 0x86), sig, 0.35)
    } else if hovered {
        mix_color((0x3A, 0x3E, 0x4A), sig, 0.35)
    } else {
        mix_color((0x24, 0x26, 0x2E), sig, 0.30)
    };
    (fill, stroke)
}
