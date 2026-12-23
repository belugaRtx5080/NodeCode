use crate::ffi::{fmt_mb_spaced, fmt_u64_spaced, FileNode};
use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

pub struct ViewportState {
    pub is_3d: bool,
    pub zoom: f32,
    pub pan: Vec2,
    pub selected_node: Option<usize>,
    pub visible_elements: usize,
    pub last_layout_size: Vec2,
}

impl Default for ViewportState {
    fn default() -> Self {
        Self {
            is_3d: false,
            zoom: 1.0,
            pan: Vec2::ZERO,
            selected_node: None,
            visible_elements: 0,
            last_layout_size: Vec2::ZERO,
        }
    }
}

impl ViewportState {
    pub fn focus_node(&mut self, node: &FileNode, viewport_size: Vec2) {
        if node.w <= 0.0 || node.h <= 0.0 {
            return;
        }
        let target_zoom = (viewport_size.x / node.w).min(viewport_size.y / node.h) * 0.85;
        self.zoom = target_zoom.clamp(0.5, 40.0);
        let center = Pos2::new(node.x + node.w * 0.5, node.y + node.h * 0.5);
        self.pan = Vec2::new(
            viewport_size.x * 0.5 - center.x * self.zoom,
            viewport_size.y * 0.5 - center.y * self.zoom,
        );
    }
}

pub fn draw_code_canvas(ui: &mut Ui, nodes: &[FileNode], state: &mut ViewportState) {
    let available = ui.available_size();
    let (response, painter) = ui.allocate_painter(available, Sense::click_and_drag());
    let rect = response.rect;

    painter.rect_filled(rect, 0.0, Color32::from_rgb(0x13, 0x14, 0x28));

    if response.dragged() {
        state.pan += response.drag_delta();
    }

    if response.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll.abs() > 0.1 {
            let factor = if scroll > 0.0 { 1.12 } else { 1.0 / 1.12 };
            let old_zoom = state.zoom;
            let new_zoom = (old_zoom * factor).clamp(0.25, 60.0);
            if let Some(pointer) = ui.input(|i| i.pointer.hover_pos()) {
                let local_p = pointer - rect.min;
                state.pan = local_p - (local_p - state.pan) * (new_zoom / old_zoom);
            }
            state.zoom = new_zoom;
        }
    }

    let mut drawn = 0usize;
    let click_pos = if response.clicked() {
        response.interact_pointer_pos()
    } else {
        None
    };

    for (idx, node) in nodes.iter().enumerate() {
        if idx == 0 {
            continue;
        }

        let mut sx = rect.min.x + state.pan.x + node.x * state.zoom;
        let mut sy = rect.min.y + state.pan.y + node.y * state.zoom;
        let sw = node.w * state.zoom;
        let mut sh = node.h * state.zoom;

        if state.is_3d {
            let iso_x = sx + sy * 0.25;
            let iso_y = sy * 0.72;
            sx = iso_x;
            sy = iso_y;
            sh *= 0.72;
        }

        if sw < 1.5 || sh < 1.5 {
            continue;
        }
  let node_rect = Rect::from_min_size(Pos2::new(sx, sy), Vec2::new(sw, sh));
if !rect.intersects(node_rect) {
continue;
}
drawn += 1;
let is_selected = state.selected_node == Some(idx);
if let Some(cp) = click_pos {
if node_rect.contains(cp) {
state.selected_node = Some(idx);
}
}
if node.is_dir {
let fill = if is_selected {
Color32::from_rgb(0x28, 0x2B, 0x4A)
} else {
Color32::from_rgb(0x18, 0x19, 0x30)
};
painter.rect_filled(node_rect, 1.0, fill);
painter.rect_stroke(
node_rect,
1.0,
Stroke::new(1.0, Color32::from_rgb(0x2C, 0x2E, 0x4E)),
StrokeKind::Inside,
);
if sw > 48.0 && sh > 18.0 {
let header_h = (16.0 * state.zoom.sqrt()).clamp(14.0, 22.0).min(sh);
let header_rect = Rect::from_min_size(node_rect.min, Vec2::new(sw, header_h));
painter.rect_filled(header_rect, 0.0, Color32::from_rgb(0x1C, 0x1D, 0x34));
let label = format!("{}  [{}]", node.name_str(), fmt_mb_spaced(node.bytes));
let clipped = painter.with_clip_rect(header_rect.shrink2(Vec2::new(4.0, 1.0)));
clipped.text(
Pos2::new(header_rect.min.x + 4.0, header_rect.center().y),
Align2::LEFT_CENTER,
label,
FontId::monospace(10.5),
Color32::from_rgb(0xC8, 0xCC, 0xDC),
);
}
} else {
let lines = node.code_lines + node.comment_lines + node.blank_lines;
let fill = if is_selected {
Color32::from_rgb(0x3B, 0x42, 0x68)
} else {
Color32::from_rgb(0x20, 0x22, 0x3C)
};
if state.is_3d && sw > 3.0 && sh > 3.0 {
let extrusion = ((lines as f32).sqrt() * 0.9 * state.zoom.sqrt()).clamp(3.0, 48.0);
let top_rect = node_rect.translate(Vec2::new(-extrusion * 0.35, -extrusion));
let side_color = Color32::from_rgb(0x17, 0x18, 0x2E);
painter.rect_filled(node_rect, 0.0, side_color);
painter.line_segment(
[node_rect.left_bottom(), top_rect.left_bottom()],
Stroke::new(1.0, Color32::from_rgb(0x32, 0x35, 0x58)),
);
painter.line_segment(
[node_rect.right_bottom(), top_rect.right_bottom()],
Stroke::new(1.0, Color32::from_rgb(0x32, 0x35, 0x58)),
);
painter.line_segment(
[node_rect.right_top(), top_rect.right_top()],
Stroke::new(1.0, Color32::from_rgb(0x32, 0x35, 0x58)),
);
painter.rect_filled(top_rect, 0.0, fill);
painter.rect_stroke(
top_rect,
0.0,
Stroke::new(1.0, Color32::from_rgb(0x3B, 0x3F, 0x66)),
StrokeKind::Inside,
);
} else {
painter.rect_filled(node_rect, 0.0, fill);
painter.rect_stroke(
node_rect,
0.0,
Stroke::new(1.0, Color32::from_rgb(0x2F, 0x32, 0x54)),
StrokeKind::Inside,
);
if sw > 12.0 && sh > 12.0 {
let hatch_step = 8.0;
let hatch_color = Color32::from_rgba_unmultiplied(0x52, 0x58, 0x85, 38);
let clipped = painter.with_clip_rect(node_rect.shrink(1.0));
let span = sw + sh;
let mut d = 0.0;
while d < span {
let p1 = Pos2::new(node_rect.min.x + d, node_rect.min.y);
let p2 = Pos2::new(node_rect.min.x + d - sh, node_rect.max.y);
clipped.line_segment([p1, p2], Stroke::new(1.0, hatch_color));
d += hatch_step;
}
}
}
if sw > 54.0 && sh > 16.0 {
let title = format!(
"{} ({})",
node.name_str(),
fmt_u64_spaced(node.code_lines)
);
let clipped = painter.with_clip_rect(node_rect.shrink(3.0));
clipped.text(
Pos2::new(node_rect.min.x + 4.0, node_rect.min.y + 3.0),
Align2::LEFT_TOP,
title,
FontId::monospace(10.0),
Color32::from_rgb(0xE6, 0xE8, 0xF0),
);
}
}
}
state.visible_elements = drawn;
}
