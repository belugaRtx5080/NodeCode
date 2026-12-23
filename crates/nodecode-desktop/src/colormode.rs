use crate::ffi::FileNode;
use crate::palette::{lang_palette, lang_signature_color, mix_color};
use egui::Color32;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    Lang,
    Density,
    Depth,
}

impl ColorMode {
    pub const ALL: [ColorMode; 3] = [ColorMode::Lang, ColorMode::Density, ColorMode::Depth];

    pub fn label(self) -> &'static str {
        match self {
            ColorMode::Lang => "Lang",
            ColorMode::Density => "Density",
            ColorMode::Depth => "Depth",
        }
    }
}

pub fn node_depth(nodes: &[FileNode], idx: usize) -> usize {
    let mut depth = 0usize;
    let mut cur = idx;
    while cur < nodes.len() && cur != 0 {
        let parent = nodes[cur].parent_idx;
        if parent == u32::MAX {
            break;
        }
        let p = parent as usize;
        if p >= nodes.len() || p == cur {
            break;
        }
        depth += 1;
        cur = p;
    }
    depth
}

fn lerp_rgb(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.0 as f32 + (b.0 as f32 - a.0 as f32) * t).round() as u8,
        (a.1 as f32 + (b.1 as f32 - a.1 as f32) * t).round() as u8,
        (a.2 as f32 + (b.2 as f32 - a.2 as f32) * t).round() as u8,
    )
}

fn density_level(node: &FileNode) -> f32 {
    let summed = node.code_lines + node.comment_lines + node.blank_lines;
    let total = if node.total_lines > 0 {
        node.total_lines as f32
    } else {
        summed as f32
    };
    let ratio = if total > 0.0 {
        node.code_lines as f32 / total
    } else {
        0.0
    };
    let size = ((node.bytes.max(1) as f32).log10() / 6.0).clamp(0.0, 1.0);
    (ratio * 0.7 + size * 0.3).clamp(0.0, 1.0)
}

const DEPTH_STEPS: [(u8, u8, u8); 6] = [
    (0x19, 0x1B, 0x30),
    (0x1F, 0x22, 0x3A),
    (0x25, 0x28, 0x42),
    (0x2B, 0x2F, 0x4A),
    (0x30, 0x35, 0x52),
    (0x34, 0x39, 0x5C),
];

fn depth_step(depth: usize) -> (u8, u8, u8) {
    DEPTH_STEPS[depth.min(DEPTH_STEPS.len() - 1)]
}

fn mode_base(
    node: &FileNode,
    lang_name: &str,
    mode: ColorMode,
    depth: usize,
    selected: bool,
    hovered: bool,
) -> (Color32, Color32, Color32) {
    match mode {
        ColorMode::Lang => {
            let sig = lang_signature_color(lang_name);
            let (fill, stroke) = lang_palette(lang_name, selected, hovered);
            (fill, stroke, sig)
        }
        ColorMode::Density => {
            let level = density_level(node);
            let mut fill = lerp_rgb((0x19, 0x1B, 0x30), (0x5C, 0x64, 0x80), level);
            let accent = lerp_rgb((0x34, 0x39, 0x5C), (0xE6, 0xE8, 0xF0), level);
            if selected {
                fill = mix_color(
                    (fill.r(), fill.g(), fill.b()),
                    Color32::from_rgb(0xC8, 0xCC, 0xD8),
                    0.18,
                );
            } else if hovered {
                fill = mix_color(
                    (fill.r(), fill.g(), fill.b()),
                    Color32::from_rgb(0xA8, 0xAE, 0xC0),
                    0.10,
                );
            }
            let stroke = if selected {
                accent
            } else if hovered {
                mix_color(
                    (accent.r(), accent.g(), accent.b()),
                    Color32::from_rgb(0xE6, 0xE8, 0xF0),
                    0.35,
                )
            } else {
                mix_color(
                    (accent.r(), accent.g(), accent.b()),
                    Color32::from_rgb(0x28, 0x2A, 0x46),
                    0.35,
                )
            };
            (fill, stroke, accent)
        }
        ColorMode::Depth => {
            let step = depth_step(depth);
            let fill = lerp_rgb(
                step,
                (0x4C, 0x53, 0x74),
                if selected {
                    0.30
                } else if hovered {
                    0.15
                } else {
                    0.0
                },
            );
            let accent = mix_color(step, Color32::from_rgb(0xE6, 0xE8, 0xF0), 0.48);
            let stroke = if selected {
                mix_color(step, Color32::from_rgb(0xE6, 0xE8, 0xF0), 0.62)
            } else if hovered {
                mix_color(step, Color32::from_rgb(0xB8, 0xBD, 0xCC), 0.42)
            } else {
                mix_color(step, Color32::from_rgb(0x8A, 0x8F, 0xA8), 0.26)
            };
            (fill, stroke, accent)
        }
    }
}

pub fn file_tile_palette(
    node: &FileNode,
    lang_name: &str,
    mode: ColorMode,
    depth: usize,
    selected: bool,
    hovered: bool,
    matches_search: bool,
    has_search: bool,
) -> (Color32, Color32, Color32) {
    let (mut fill, mut stroke, mut accent) =
        mode_base(node, lang_name, mode, depth, selected, hovered);
    if !matches_search {
        fill = Color32::from_rgb(0x11, 0x12, 0x16);
        stroke = Color32::from_rgb(0x1C, 0x1E, 0x26);
        accent = mix_color((0x30, 0x32, 0x3A), accent, 0.35);
    } else if has_search {
        stroke = Color32::from_rgb(0x6C, 0x76, 0x90);
    }
    (fill, stroke, accent)
}

pub fn dir_tile_palette(
    depth: usize,
    mode: ColorMode,
    selected: bool,
    hovered: bool,
) -> (Color32, Color32) {
    if mode == ColorMode::Depth {
        let step = depth_step(depth);
        let fill = lerp_rgb(
            step,
            (0x56, 0x5E, 0x80),
            if selected {
                0.42
            } else if hovered {
                0.20
            } else {
                0.0
            },
        );
        let stroke = if selected {
            mix_color(step, Color32::from_rgb(0xE6, 0xE8, 0xF0), 0.58)
        } else if hovered {
            mix_color(step, Color32::from_rgb(0xB8, 0xBD, 0xCC), 0.40)
        } else {
            mix_color(step, Color32::from_rgb(0x8A, 0x8F, 0xA8), 0.24)
        };
        return (fill, stroke);
    }
    let fill = if selected {
        Color32::from_rgb(0x1B, 0x1E, 0x26)
    } else if hovered {
        Color32::from_rgb(0x16, 0x19, 0x20)
    } else {
        Color32::from_rgb(0x13, 0x15, 0x1B)
    };
    let stroke = if selected {
        Color32::from_rgb(0x4C, 0x55, 0x6A)
    } else if hovered {
        Color32::from_rgb(0x33, 0x38, 0x46)
    } else {
        Color32::from_rgb(0x24, 0x27, 0x30)
    };
    (fill, stroke)
}
