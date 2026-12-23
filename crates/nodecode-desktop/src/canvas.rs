use crate::ffi::{FileNode, LangStats};
use crate::theme::BG_VIEWPORT;
use crate::tiles::{draw_directory_tile, draw_file_tile};
use egui::{Color32, Pos2, Rect, Sense, Ui, Vec2};
use std::collections::HashMap;
use std::io::Read;

pub struct ViewportState {
    pub is_3d: bool,
    pub zoom: f32,
    pub target_zoom: f32,
    pub pan: Vec2,
    pub target_pan: Vec2,
    pub selected_node: Option<usize>,
    pub hovered_node: Option<usize>,
    pub visible_elements: usize,
    pub last_layout_size: Vec2,
    pub search_query: String,
    pub file_cache: HashMap<String, Vec<String>>,
}

impl Default for ViewportState {
    fn default() -> Self {
        Self {
            is_3d: false,
            zoom: 1.0,
            target_zoom: 1.0,
            pan: Vec2::ZERO,
            target_pan: Vec2::ZERO,
            selected_node: None,
            hovered_node: None,
            visible_elements: 0,
            last_layout_size: Vec2::ZERO,
            search_query: String::new(),
            file_cache: HashMap::new(),
        }
    }
}

impl ViewportState {
    pub fn focus_node(&mut self, node: &FileNode, viewport_size: Vec2) {
        if node.w <= 0.0 || node.h <= 0.0 || viewport_size.x <= 0.0 {
            return;
        }
        let z = (viewport_size.x / node.w).min(viewport_size.y / node.h) * 0.88;
        self.target_zoom = z.clamp(0.4, 120.0);
        let center = Pos2::new(node.x + node.w * 0.5, node.y + node.h * 0.5);
        self.target_pan = Vec2::new(
            viewport_size.x * 0.5 - center.x * self.target_zoom,
            viewport_size.y * 0.5 - center.y * self.target_zoom,
        );
    }

    pub fn reset_view(&mut self) {
        self.target_zoom = 1.0;
        self.target_pan = Vec2::ZERO;
    }

    fn get_cached_lines(&mut self, path: &str) -> &[String] {
        if !self.file_cache.contains_key(path) {
            let lines = match std::fs::File::open(path) {
                Ok(file) => {
                    let mut limited = file.take(48 * 1024);
                    let mut buf = Vec::new();
                    if limited.read_to_end(&mut buf).is_err() {
                        Vec::new()
                    } else if buf.iter().take(512).any(|b| *b == 0) {
                        Vec::new()
                    } else {
                        String::from_utf8_lossy(&buf)
                            .lines()
                            .take(180)
                            .map(|l| l.replace('\t', "    "))
                            .collect()
                    }
                }
                Err(_) => Vec::new(),
            };
            self.file_cache.insert(path.to_string(), lines);
        }
        self.file_cache.get(path).map(|v| v.as_slice()).unwrap_or(&[])
    }
}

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

pub fn draw_code_canvas(
    ui: &mut Ui,
    nodes: &[FileNode],
    langs: &[LangStats],
    state: &mut ViewportState,
) {
    let available = ui.available_size();
    let (response, painter) = ui.allocate_painter(available, Sense::click_and_drag());
    let rect = response.rect;
    painter.rect_filled(rect, 0.0, BG_VIEWPORT);
    if response.dragged() {
        let delta = response.drag_delta();
        state.pan += delta;
        state.target_pan += delta;
    }
    if response.secondary_clicked() {
        state.reset_view();
    }
    if response.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll.abs() > 0.02 {
            let factor = (1.0 + scroll * 0.0028).clamp(0.75, 1.35);
            let old_target = state.target_zoom;
            let new_target = (old_target * factor).clamp(0.3, 140.0);
            if let Some(pointer) = ui.input(|i| i.pointer.hover_pos()) {
                let local_p = pointer - rect.min;
                state.target_pan =
                    local_p - (local_p - state.target_pan) * (new_target / old_target);
            }
            state.target_zoom = new_target;
        }
    }
    let dt = ui.input(|i| i.stable_dt).clamp(0.001, 0.05);
    let lerp_t = 1.0 - (-24.0 * dt).exp();
    if (state.zoom - state.target_zoom).abs() > 0.0003
        || (state.pan - state.target_pan).length() > 0.03
    {
        state.zoom += (state.target_zoom - state.zoom) * lerp_t;
        state.pan += (state.target_pan - state.pan) * lerp_t;
        ui.ctx().request_repaint();
    } else {
        state.zoom = state.target_zoom;
        state.pan = state.target_pan;
    }
    let zoom = state.zoom;
    let pan = state.pan;
    let is_3d = state.is_3d;
    let mut drawn = 0usize;
    let hover_pos = ui.input(|i| i.pointer.hover_pos());
    let click_pos = if response.clicked() {
        response.interact_pointer_pos()
    } else {
        None
    };
    let double_click_pos = if response.double_clicked() {
        response.interact_pointer_pos()
    } else {
        None
    };
    state.hovered_node = None;
    let query_lower = state.search_query.trim().to_lowercase();
    let has_search = !query_lower.is_empty();
    let mut focus_target: Option<FileNode> = None;

    for (idx, node) in nodes.iter().enumerate() {
        if idx == 0 {
            continue;
        }
        let mut sx = rect.min.x + pan.x + node.x * zoom;
        let mut sy = rect.min.y + pan.y + node.y * zoom;
        let sw = node.w * zoom;
        let mut sh = node.h * zoom;
        if is_3d {
            sx += sy * 0.20;
            sy *= 0.75;
            sh *= 0.75;
        }
        if sw < 1.2 || sh < 1.2 {
            continue;
        }
        let node_rect = Rect::from_min_size(Pos2::new(sx, sy), Vec2::new(sw, sh));
        if !rect.intersects(node_rect) {
            continue;
        }
        drawn += 1;
        let is_selected = state.selected_node == Some(idx);
        let is_hovered = hover_pos.map(|hp| node_rect.contains(hp)).unwrap_or(false);
        if is_hovered {
            state.hovered_node = Some(idx);
        }
        if let Some(cp) = click_pos {
            if node_rect.contains(cp) {
                state.selected_node = Some(idx);
            }
        }
        if let Some(dcp) = double_click_pos {
            if node_rect.contains(dcp) {
                state.selected_node = Some(idx);
                focus_target = Some(*node);
            }
        }
        let matches_search = if has_search {
            node.name_str().to_lowercase().contains(&query_lower)
        } else {
            true
        };
        if node.is_dir {
            draw_directory_tile(
                &painter,
                node_rect,
                sw,
                sh,
                zoom,
                is_selected,
                is_hovered,
                node,
            );
            continue;
        }
        let lang_name = langs
            .get(node.lang_idx as usize)
            .map(|l| l.name_str())
            .unwrap_or_else(|| "Other".to_string());
        let path_str = node.path_str();
        let code_lines = state.get_cached_lines(&path_str);
        draw_file_tile(
            &painter,
            node_rect,
            sw,
            sh,
            zoom,
            node,
            &lang_name,
            is_selected,
            is_hovered,
            matches_search,
            has_search,
            is_3d,
            code_lines,
        );
    }

    if let Some(target_node) = focus_target {
        state.focus_node(&target_node, available);
        ui.ctx().request_repaint();
    }
    state.visible_elements = drawn;
}
