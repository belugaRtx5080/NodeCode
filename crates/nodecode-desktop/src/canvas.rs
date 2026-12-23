use crate::camera3d::{fit_distance, key_translation, wrap_angle, OrbitCamera};
use crate::colormode::ColorMode;
use crate::ffi::{FileNode, LangStats};
use crate::lod::DrawStats;
use crate::render2d::draw_scene_2d;
use crate::render3d::draw_scene_3d;
use crate::theme::BG_VIEWPORT;
use egui::{PointerButton, Pos2, Sense, Ui, Vec2};
use std::collections::HashMap;
pub use crate::source::cached_lines;

pub const DEFAULT_YAW: f32 = 0.65;
pub const DEFAULT_PITCH: f32 = 0.75;
const MIN_CAM_DISTANCE: f32 = 35.0;
const MAX_CAM_DISTANCE: f32 = 25_000.0;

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
    pub cam_distance: f32,
    pub cam_target: Vec2,
    pub target_yaw: f32,
    pub target_pitch: f32,
    pub target_distance: f32,
    pub target_cam_target: Vec2,
    pub focused_dir_idx: usize,
    pub color_mode: ColorMode,
    pub scroll_tree_to_selected: bool,
    pub rendered_3d: bool,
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
            cam_distance: 0.0,
            cam_target: Vec2::ZERO,
            target_yaw: DEFAULT_YAW,
            target_pitch: DEFAULT_PITCH,
            target_distance: 0.0,
            target_cam_target: Vec2::ZERO,
            focused_dir_idx: 0,
            color_mode: ColorMode::Lang,
            scroll_tree_to_selected: false,
            rendered_3d: false,
        }
    }
}

impl ViewportState {
    pub fn focus_node(&mut self, node: &FileNode, viewport_size: Vec2) {
        if self.is_3d {
            self.focus_node_3d(node, viewport_size);
            return;
        }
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

    pub fn focus_node_3d(&mut self, node: &FileNode, viewport_size: Vec2) {
        if node.w <= 0.0 || node.h <= 0.0 || viewport_size.y <= 0.0 {
            return;
        }
        let height = if node.is_dir {
            0.0
        } else {
            crate::blocks3d::extrusion_h(node)
        };
        let size = node.w.abs().max(node.h.abs()).max(height).max(24.0);
        let focal = viewport_size.y.max(1.0) * 0.9;
        let target_px = (viewport_size.x.min(viewport_size.y) * 0.55).max(1.0);
        let distance = (size * 1.15 * focal / target_px).clamp(MIN_CAM_DISTANCE, MAX_CAM_DISTANCE);
        self.target_cam_target = Vec2::new(node.x + node.w * 0.5, node.y + node.h * 0.5);
        self.target_distance = distance;
    }

    pub fn reset_view(&mut self) {
        self.zoom = 1.0; self.target_zoom = 1.0;
        self.pan = Vec2::ZERO; self.target_pan = Vec2::ZERO;
        self.yaw = DEFAULT_YAW; self.pitch = DEFAULT_PITCH;
        self.target_yaw = DEFAULT_YAW; self.target_pitch = DEFAULT_PITCH;
        self.cam_distance = 0.0; self.target_distance = 0.0;
        self.cam_target = Vec2::ZERO; self.target_cam_target = Vec2::ZERO;
    }
}

pub fn draw_code_canvas(
    ui: &mut Ui,
    nodes: &[FileNode],
    langs: &[LangStats],
    state: &mut ViewportState,
) {
    let available = ui.available_size().max(Vec2::ZERO);
    if available.x <= 1.0 || available.y <= 1.0 {
        state.visible_elements = 0;
        state.code_strips = 0;
        state.text_lines = 0;
        return;
    }
    let (response, painter) = ui.allocate_painter(available, Sense::click_and_drag());
    let rect = response.rect;
    painter.rect_filled(rect, 0.0, BG_VIEWPORT);

    let is_3d = state.is_3d;
    let mode_switched = state.rendered_3d != is_3d;
    state.rendered_3d = is_3d;
    let focused = state.focused_dir_idx;
    if mode_switched && focused > 0 && focused < nodes.len() {
        if is_3d {
            state.focus_node_3d(&nodes[focused], available);
            state.cam_distance = state.target_distance;
            state.cam_target = state.target_cam_target;
        } else {
            state.focus_node(&nodes[focused], available);
        }
    }
    let layout_w = nodes.first().map(|n| n.w).unwrap_or(available.x).max(64.0);
    let layout_h = nodes.first().map(|n| n.h).unwrap_or(available.y).max(64.0);
    if is_3d && state.target_distance <= 0.0 {
        if focused > 0 && focused < nodes.len() {
            state.focus_node_3d(&nodes[focused], available);
            state.cam_distance = state.target_distance;
            state.cam_target = state.target_cam_target;
        } else {
            let center = Vec2::new(layout_w * 0.5, layout_h * 0.5);
            let fit = fit_distance(layout_w, layout_h, rect);
            state.cam_target = center;
            state.target_cam_target = center;
            state.cam_distance = fit;
            state.target_distance = fit;
        }
    }

    let primary_drag = response.dragged_by(PointerButton::Primary);
    let middle_drag = response.dragged_by(PointerButton::Middle);
    let secondary_drag = response.dragged_by(PointerButton::Secondary);
    let alt_down = ui.input(|i| i.modifiers.alt);
    let middle_down = ui.input(|i| i.pointer.button_down(PointerButton::Middle));
    let secondary_down = ui.input(|i| i.pointer.button_down(PointerButton::Secondary));
    let orbit_active = is_3d
        && (secondary_drag
            || middle_drag
            || (alt_down && primary_drag)
            || (response.hovered() && (middle_down || secondary_down)));
    let pointer_delta = ui.input(|i| i.pointer.delta());
    if orbit_active {
        state.target_yaw = wrap_angle(state.target_yaw + pointer_delta.x * 0.0075);
        state.target_pitch = wrap_angle(state.target_pitch - pointer_delta.y * 0.006);
        ui.ctx().request_repaint();
    } else if primary_drag {
        let delta = response.drag_delta();
        if is_3d {
            let cam = OrbitCamera::new(rect, state.yaw, state.pitch, state.cam_distance.max(1.0), state.cam_target);
            state.target_cam_target += cam.pan_delta(delta);
            ui.ctx().request_repaint();
        } else {
            state.pan += delta;
            state.target_pan += delta;
        }
    }
    if response.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll.abs() > 0.02 {
            if is_3d {
                let factor = (1.0 - scroll * 0.0016).clamp(0.72, 1.38);
                let old_d = state.target_distance.max(1.0);
                let new_d = (old_d * factor).clamp(MIN_CAM_DISTANCE, MAX_CAM_DISTANCE);
                let current_d = state.cam_distance.max(1.0);
                let ratio = new_d / current_d;
                if let Some(pointer) = ui.input(|i| i.pointer.hover_pos()) {
                    let pick_cam = OrbitCamera::new(rect, state.yaw, state.pitch, current_d, state.cam_target);
                    if let Some(ground) = pick_cam.ground_point(pointer) {
                        state.target_cam_target = ground + (state.cam_target - ground) * ratio;
                    }
                }
                state.target_distance = new_d;
            } else {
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
    }

    let dt = ui.input(|i| i.stable_dt).clamp(0.001, 0.05);
    if is_3d {
        let key_move = key_translation(ui, state.yaw, state.target_distance, dt);
        if key_move.length_sq() > 0.0 {
            state.target_cam_target += key_move;
            ui.ctx().request_repaint();
        }
    }
    let lerp_t = 1.0 - (-24.0 * dt).exp();
    let mut animating = false;
    if (state.zoom - state.target_zoom).abs() > 0.0003
        || (state.pan - state.target_pan).length() > 0.03
    {
        state.zoom += (state.target_zoom - state.zoom) * lerp_t;
        state.pan += (state.target_pan - state.pan) * lerp_t;
        animating = true;
    } else {
        state.zoom = state.target_zoom;
        state.pan = state.target_pan;
    }
    if is_3d {
        let cam_moving = (state.yaw - state.target_yaw).abs() > 0.0002
            || (state.pitch - state.target_pitch).abs() > 0.0002
            || (state.cam_distance - state.target_distance).abs() > 0.05
            || (state.cam_target - state.target_cam_target).length() > 0.03;
        if cam_moving {
            state.yaw += (state.target_yaw - state.yaw) * lerp_t;
            state.pitch += (state.target_pitch - state.pitch) * lerp_t;
            state.cam_distance += (state.target_distance - state.cam_distance) * lerp_t;
            state.cam_target += (state.target_cam_target - state.cam_target) * lerp_t;
            animating = true;
        } else {
            state.yaw = state.target_yaw;
            state.pitch = state.target_pitch;
            state.cam_distance = state.target_distance;
            state.cam_target = state.target_cam_target;
        }
    }
    if animating {
        ui.ctx().request_repaint();
    }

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
    let (drawn, focus_target) = if is_3d {
        let cam = OrbitCamera::new(rect, state.yaw, state.pitch, state.cam_distance.max(1.0), state.cam_target);
        draw_scene_3d(&painter, rect, &cam, nodes, langs, state, hover_pos, click_pos, double_click_pos, &query_lower, has_search, &mut stats)
    } else {
        draw_scene_2d(&painter, rect, nodes, langs, state, hover_pos, click_pos, double_click_pos, &query_lower, has_search, &mut stats)
    };
    state.code_strips = stats.code_strips;
    state.text_lines = stats.text_lines;
    state.visible_elements = drawn;
    if let Some(target_node) = focus_target {
        state.focus_node(&target_node, available);
        ui.ctx().request_repaint();
    }
}
