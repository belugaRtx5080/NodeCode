use egui::Color32;

pub fn lang_signature_color(lang_name: &str) -> Color32 {
    match lang_name {
        "C" => Color32::from_rgb(0x63, 0x7F, 0x9B),
        "C++" => Color32::from_rgb(0x7D, 0x73, 0x9B),
        "Rust" => Color32::from_rgb(0x9A, 0x6F, 0x5F),
        "Python" => Color32::from_rgb(0x6D, 0x89, 0x7D),
        "JavaScript" => Color32::from_rgb(0x97, 0x8A, 0x5E),
        "TypeScript" => Color32::from_rgb(0x63, 0x7D, 0x9B),
        "Shader" => Color32::from_rgb(0x62, 0x89, 0x8C),
        "Shell" => Color32::from_rgb(0x72, 0x82, 0x6E),
        "Config" | "Text" | "Other" => Color32::from_rgb(0x5A, 0x60, 0x70),
        _ => Color32::from_rgb(0x5A, 0x60, 0x70),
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
        (0x20, 0x23, 0x2B)
    } else if hovered {
        (0x1C, 0x1F, 0x27)
    } else {
        (0x19, 0x1B, 0x22)
    };
    let tint = if selected {
        0.22
    } else if hovered {
        0.15
    } else {
        0.09
    };
    let fill = mix_color(base, sig, tint);
    let stroke = if selected {
        mix_color((0x5A, 0x61, 0x72), sig, 0.30)
    } else if hovered {
        mix_color((0x36, 0x3A, 0x46), sig, 0.24)
    } else {
        mix_color((0x26, 0x2A, 0x34), sig, 0.16)
    };
    (fill, stroke)
}
