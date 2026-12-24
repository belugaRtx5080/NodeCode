use crate::camera3d::{fit_distance, OrbitCamera};
use crate::colormode::ColorMode;
use crate::ffi::{FileNode, ProjectIndex};
use crate::hatch::draw_diagonal_hatch;
use crate::lod::DrawStats;
use crate::prep_overlay::PrepProgress;
use crate::render2d::draw_scene_2d;
use crate::render3d::draw_scene_3d;
use crate::source::SourceCache;
use crate::theme::BG_VIEWPORT;
use crate::viewport_input::apply_canvas_input;
use egui::{Pos2, Sense, Ui, Vec2};

pub const DEFAULT_YAW: f32 = 0.65;
pub const DEFAULT_PITCH: f32 = 0.75;
pub const WORLD_WIDTH: f32 = 4096.0;
pub const WORLD_HEIGHT: f32 = 2560.0;
pub const SCENE_MARGIN: f32 = 12.0;
const MIN_CAM_DISTANCE: f32 = 35.0;
const MAX_CAM_DISTANCE: f32 = 25_000.0;

pub fn world_dims_for_viewport(viewport: Vec2) -> Vec2 {
    let raw = if viewport.x > 16.0 && viewport.y > 16.0 {
        viewport
    } else {
        Vec2::new(910.0, 850.0)
    };
    let inset = Vec2::splat(SCENE_MARGIN * 2.0);
    let vp = if raw.x > inset.x + 16.0 && raw.y > inset.y + 16.0 {
        raw - inset
    } else {
        raw
    };
    let aspect = (vp.x / vp.y).clamp(0.1, 16.0);
    Vec2::new(WORLD_WIDTH, WORLD_WIDTH / aspect)
}

pub struct ViewportState {
    pub is_3d: bool,
    pub zoom: f32,
    pub target_zoom: f32,
    pub pan: Vec2,
    pub target_pan: Vec2,
    pub selected_node: Option<usize>,
    pub hovered_node: Option<usize>,
    pub visible_elements: usize,
    pub glyph_quads: usize,
    pub text_lines: usize,
    pub last_layout_size: Vec2,
    pub search_query: String,
    pub source_cache: SourceCache,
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
    pub world_fitted: bool,
    pub layout_dirty: bool,
    pub query_buf: Vec<u32>,
    pub gpu_enabled: bool,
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
            glyph_quads: 0,
            text_lines: 0,
            last_layout_size: Vec2::ZERO,
            search_query: String::new(),
            source_cache: SourceCache::new(),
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
            world_fitted: false,
            layout_dirty: false,
            query_buf: Vec::new(),
            gpu_enabled: false,
        }
    }
}

impl ViewportState {
    pub fn fit_world(&mut self, world_w: f32, world_h: f32, viewport_size: Vec2) {
        if world_w <= 0.0 || world_h <= 0.0 || viewport_size.x <= 1.0 || viewport_size.y <= 1.0 {
            return;
        }
        let z = (viewport_size.x / world_w).min(viewport_size.y / world_h);
        self.zoom = z;
        self.target_zoom = z;
        self.pan = Vec2::new(
            (viewport_size.x - world_w * z) * 0.5,
            (viewport_size.y - world_h * z) * 0.5,
        );
        self.target_pan = self.pan;
        self.world_fitted = true;
    }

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
        self.zoom = 1.0;
        self.target_zoom = 1.0;
        self.pan = Vec2::ZERO;
        self.target_pan = Vec2::ZERO;
        self.yaw = DEFAULT_YAW;
        self.pitch = DEFAULT_PITCH;
        self.target_yaw = DEFAULT_YAW;
        self.target_pitch = DEFAULT_PITCH;
        self.cam_distance = 0.0;
        self.target_distance = 0.0;
        self.cam_target = Vec2::ZERO;
        self.target_cam_target = Vec2::ZERO;
        self.world_fitted = false;
    }
}
pub fn draw_code_canvas(ui: &mut Ui, index: &ProjectIndex, state: &mut ViewportState) {
    let nodes = index.nodes_slice();
    let lang_count = index.lang_count.min(index.langs.len());
    let langs = &index.langs[..lang_count];
    let available = ui.available_size().max(Vec2::ZERO);
    if available.x <= 1.0 || available.y <= 1.0 {
        state.visible_elements = 0;
        state.glyph_quads = 0;
        state.text_lines = 0;
        return;
    }
    let (response, painter) = ui.allocate_painter(available, Sense::click_and_drag());
    let rect = response.rect;
    painter.rect_filled(rect, 0.0, BG_VIEWPORT);
    draw_diagonal_hatch(&painter, rect);
    let scene = rect.shrink(SCENE_MARGIN);
    let scene_rect = if scene.width() > 16.0 && scene.height() > 16.0 {
        scene
    } else {
        rect
    };
    let scene_size = scene_rect.size();
    let is_3d = state.is_3d;
    let mode_switched = state.rendered_3d != is_3d;
    state.rendered_3d = is_3d;
    let layout_w = nodes.first().map(|n| n.w).unwrap_or(WORLD_WIDTH).max(64.0);
    let layout_h = nodes.first().map(|n| n.h).unwrap_or(WORLD_HEIGHT).max(64.0);
    if !state.world_fitted && !is_3d && !nodes.is_empty() {
        state.fit_world(layout_w, layout_h, scene_size);
    }
    let focused = state.focused_dir_idx;
    if mode_switched && focused > 0 && focused < nodes.len() {
        if is_3d {
            state.focus_node_3d(&nodes[focused], scene_size);
            state.cam_distance = state.target_distance;
            state.cam_target = state.target_cam_target;
        } else {
            state.focus_node(&nodes[focused], scene_size);
        }
    }
    if is_3d && state.target_distance <= 0.0 {
        if focused > 0 && focused < nodes.len() {
            state.focus_node_3d(&nodes[focused], scene_size);
            state.cam_distance = state.target_distance;
            state.cam_target = state.target_cam_target;
        } else {
            let center = Vec2::new(layout_w * 0.5, layout_h * 0.5);
            let fit = fit_distance(layout_w, layout_h, scene_rect);
            state.cam_target = center;
            state.target_cam_target = center;
            state.cam_distance = fit;
            state.target_distance = fit;
        }
    }
    let animating = apply_canvas_input(ui, &response, scene_rect, state, is_3d);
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
        let cam = OrbitCamera::new(
            scene_rect,
            state.yaw,
            state.pitch,
            state.cam_distance.max(1.0),
            state.cam_target,
        );
        draw_scene_3d(
            &painter,
            scene_rect,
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
        )
    } else {
        draw_scene_2d(
            &painter,
            scene_rect,
            index,
            state,
            hover_pos,
            click_pos,
            double_click_pos,
            &query_lower,
            has_search,
            &mut stats,
        )
    };
    state.glyph_quads = stats.glyph_quads;
    state.text_lines = stats.text_lines;
    state.visible_elements = drawn;
    if let Some(target_node) = focus_target {
        state.focus_node(&target_node, scene_size);
        ui.ctx().request_repaint();
    }
}
pub fn draw_preparing_canvas(ui: &mut Ui, state: &mut ViewportState, progress: &PrepProgress) {
    let available = ui.available_size().max(Vec2::ZERO);
    if available.x <= 1.0 || available.y <= 1.0 {
        return;
    }
    let (response, painter) = ui.allocate_painter(available, Sense::hover());
    painter.rect_filled(response.rect, 0.0, BG_VIEWPORT);
    draw_diagonal_hatch(&painter, response.rect);
    state.visible_elements = 0;
    state.glyph_quads = 0;
    state.text_lines = 0;
    crate::prep_overlay::draw_preparing(ui, response.rect, progress);
}
