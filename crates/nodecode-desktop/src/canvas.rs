use crate::camera3d::OrbitCamera;
use crate::ffi::{FileNode, LangStats};
use crate::lod::DrawStats;
use crate::render3d::draw_scene_3d;
use crate::theme::BG_VIEWPORT;
use crate::tiles::{draw_directory_tile, draw_file_tile};
use egui::{PointerButton, Pos2, Rect, Sense, Ui, Vec2};
use std::collections::HashMap;
use std::io::Read;

pub const DEFAULT_YAW: f32 = 0.58;
pub const DEFAULT_PITCH: f32 = 0.92;

pub struct ViewportState {
    pub is_3d: bool,
    pub zoom: f32,
    pub target_zoom: f32,
    pub pan: Vec2,
    pub target_pan: Vec2,
    pub selected_node: Option<usize>,
    pub hovered_node: Option<usize>,
    pub visible_elements: usize,
    pub code_strips: usize,
    pub text_lines: usize,
    pub last_layout_size: Vec2,
    pub search_query: String,
    pub file_cache: HashMap<String, Vec<String>>,
    pub yaw: f32,
    pub pitch: f32,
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
            code_strips: 0,
            text_lines: 0,
            last_layout_size: Vec2::ZERO,
            search_query: String::new(),
            file_cache: HashMap::new(),
            yaw: DEFAULT_YAW,
            pitch: DEFAULT_PITCH,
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
        self.yaw = DEFAULT_YAW;
        self.pitch = DEFAULT_PITCH;
    }
}

fn load_lines(path: &str) -> Vec<String> {
    match std::fs::File::open(path) {
        Ok(file) => {
            let mut limited = file.take(160 * 1024);
            let mut buf = Vec::new();
            if limited.read_to_end(&mut buf).is_err() {
                Vec::new()
            } else if buf.iter().take(512).any(|b| *b == 0) {
                Vec::new()
            } else {
                String::from_utf8_lossy(&buf)
                    .lines()
                    .take(1024)
                    .map(|l| l.replace('\t', "    "))
                    .collect()
            }
        }
        Err(_) => Vec::new(),
    }
}

pub fn cached_lines<'a>(cache: &'a mut HashMap<String, Vec<String>>, path: &str) -> &'a [String] {
    if !cache.contains_key(path) {
        let lines = load_lines(path);
        cache.insert(path.to_string(), lines);
    }
    cache.get(path).map(|v| v.as_slice()).unwrap_or(&[])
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

    let is_3d = state.is_3d;
    let alt_down = ui.input(|i| i.modifiers.alt);
    let middle_down = ui.input(|i| i.pointer.button_down(PointerButton::Middle));
    let primary_drag = response.dragged_by(PointerButton::Primary);
    let orbit_active = is_3d
        && ((alt_down && primary_drag)
            || response.dragged_by(PointerButton::Middle)
            || (response.hovered() && middle_down));
    if orbit_active {
        let delta = ui.input(|i| i.pointer.delta());
        state.yaw += delta.x * 0.008;
        state.pitch = (state.pitch - delta.y * 0.006).clamp(0.14, 1.46);
        ui.ctx().request_repaint();
    } else if primary_drag {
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
    let mut stats = DrawStats::default();
    let mut focus_target: Option<FileNode> = None;
    let drawn: usize;
    if is_3d {
        let layout_w = nodes.first().map(|n| n.w).unwrap_or(available.x).max(64.0);
        let layout_h = nodes.first().map(|n| n.h).unwrap_or(available.y).max(64.0);
        let view_center = rect.center() + pan;
        let cam = OrbitCamera::new(
            layout_w, layout_h, view_center, state.yaw, state.pitch, zoom,
        );
        let (d3, f3) = draw_scene_3d(
            &painter,
            rect,
            &cam,
            nodes,
            langs,
            state,
            hover_pos,
            click_pos,
            double_click_pos,
            &query_lower,
            has_search,
            &mut stats,
        );
        drawn = d3;
        focus_target = f3;
    } else {
        let mut count = 0usize;
        for (idx, node) in nodes.iter().enumerate() {
            if idx == 0 {
                continue;
            }
            let sx = rect.min.x + pan.x + node.x * zoom;
            let sy = rect.min.y + pan.y + node.y * zoom;
            let sw = node.w * zoom;
            let sh = node.h * zoom;
            if sw < 1.2 || sh < 1.2 {
                continue;
            }
            let node_rect = Rect::from_min_size(Pos2::new(sx, sy), Vec2::new(sw, sh));
            if !rect.intersects(node_rect) {
                continue;
            }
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
            let selected = state.selected_node == Some(idx);
            count += 1;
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
                    selected,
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
            let code_lines = cached_lines(&mut state.file_cache, &path_str);
            draw_file_tile(
                &painter,
                node_rect,
                sw,
                sh,
                zoom,
                node,
                &lang_name,
                selected,
                is_hovered,
                matches_search,
                has_search,
                code_lines,
                &mut stats,
            );
        }
        drawn = count;
    }
    state.code_strips = stats.code_strips;
    state.text_lines = stats.text_lines;
    state.visible_elements = drawn;
    if let Some(target_node) = focus_target {
        state.focus_node(&target_node, available);
        ui.ctx().request_repaint();
    }
}
