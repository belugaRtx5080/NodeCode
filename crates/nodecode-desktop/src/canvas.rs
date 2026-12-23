use crate::ffi::{fmt_mb_spaced, fmt_u64_spaced, FileNode, LangStats};
use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};
use std::collections::HashMap;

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
            let lines = match std::fs::read_to_string(path) {
                Ok(content) => content
                    .lines()
                    .take(180)
                    .map(|l| l.replace('\t', "    "))
                    .collect(),
                Err(_) => Vec::new(),
            };
            self.file_cache.insert(path.to_string(), lines);
        }
        self.file_cache.get(path).map(|v| v.as_slice()).unwrap_or(&[])
    }
}

fn lang_palette(lang_name: &str, selected: bool, hovered: bool) -> (Color32, Color32) {
    let base: (u8, u8, u8) = match lang_name {
        "C" => (38, 52, 72),
        "C++" => (48, 46, 74),
        "Rust" => (72, 46, 42),
        "Python" => (42, 60, 56),
        "JavaScript" | "TypeScript" => (64, 58, 40),
        "Shader" => (36, 62, 68),
        "Shell" => (46, 54, 48),
        "Config" => (42, 44, 54),
        _ => (34, 36, 44),
    };

    let boost: u8 = if selected {
        26
    } else if hovered {
        12
    } else {
        0
    };

    let fill = Color32::from_rgb(
        base.0.saturating_add(boost),
        base.1.saturating_add(boost),
        base.2.saturating_add(boost + 4),
    );
    let stroke = if selected {
        Color32::from_rgb(155, 162, 184)
    } else if hovered {
        Color32::from_rgb(108, 114, 134)
    } else {
        Color32::from_rgb(
            base.0.saturating_add(18),
            base.1.saturating_add(20),
            base.2.saturating_add(24),
        )
    };
    (fill, stroke)
}

fn classify_code_line_color(line: &str) -> Color32 {
    let t = line.trim_start();
    if t.starts_with("//") || t.starts_with('#') || t.starts_with("/*") || t.starts_with('*') {
        Color32::from_rgb(0x6E, 0x74, 0x86)
    } else if t.starts_with("fn ")
        || t.starts_with("pub ")
        || t.starts_with("struct ")
        || t.starts_with("impl ")
        || t.starts_with("typedef ")
        || t.starts_with("static ")
        || t.starts_with("void ")
        || t.starts_with("int ")
        || t.starts_with("def ")
        || t.starts_with("class ")
{
Color32::from_rgb(0x9E, 0xB4, 0xD4)
} else if t.starts_with("use ") || t.starts_with("import ") || t.starts_with("from ") {
Color32::from_rgb(0x8C, 0x9E, 0xB8)
} else {
Color32::from_rgb(0xC8, 0xCD, 0xDA)
}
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
painter.rect_filled(rect, 0.0, Color32::from_rgb(0x12, 0x13, 0x17));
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
let mut sx = rect.min.x + state.pan.x + node.x * state.zoom;
let mut sy = rect.min.y + state.pan.y + node.y * state.zoom;
let sw = node.w * state.zoom;
let mut sh = node.h * state.zoom;
if state.is_3d {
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
let fill = if is_selected {
Color32::from_rgb(0x1E, 0x20, 0x28)
} else {
Color32::from_rgb(0x16, 0x17, 0x1D)
};
painter.rect_filled(node_rect, 1.0, fill);
painter.rect_stroke(
node_rect,
1.0,
Stroke::new(1.0_f32, Color32::from_rgb(0x25, 0x27, 0x30)),
StrokeKind::Inside,
);
if sw > 42.0 && sh > 16.0 {
let header_h = (15.0 * state.zoom.powf(0.3)).clamp(14.0, 19.0).min(sh);
let header_rect = Rect::from_min_size(node_rect.min, Vec2::new(sw, header_h));
painter.rect_filled(header_rect, 0.0, Color32::from_rgb(0x1B, 0x1C, 0x23));
let label = format!("{}  {}", node.name_str(), fmt_mb_spaced(node.bytes));
let clipped = painter.with_clip_rect(header_rect.shrink2(Vec2::new(4.0, 1.0)));
clipped.text(
Pos2::new(header_rect.min.x + 4.0, header_rect.center().y),
Align2::LEFT_CENTER,
label,
FontId::monospace(10.0),
Color32::from_rgb(0xAC, 0xB0, 0xBE),
);
}
} else {
let lang_name = langs
.get(node.lang_idx as usize)
.map(|l| l.name_str())
.unwrap_or_else(|| "Other".to_string());
let (mut fill, mut stroke_col) = lang_palette(&lang_name, is_selected, is_hovered);
if !matches_search {
fill = Color32::from_rgb(0x17, 0x18, 0x1E);
stroke_col = Color32::from_rgb(0x22, 0x24, 0x2C);
} else if has_search {
stroke_col = Color32::from_rgb(0x9E, 0xA8, 0xC8);
}
let lines_total = node.code_lines + node.comment_lines + node.blank_lines;
let target_rect = if state.is_3d && sw > 3.0 && sh > 3.0 {
let extrusion =
((lines_total as f32).sqrt() * 0.85 * state.zoom.sqrt()).clamp(3.0, 46.0);
let top_rect = node_rect.translate(Vec2::new(-extrusion * 0.30, -extrusion));
painter.rect_filled(node_rect, 0.0, Color32::from_rgb(0x14, 0x15, 0x1B));
painter.line_segment(
[node_rect.left_bottom(), top_rect.left_bottom()],
Stroke::new(1.0_f32, Color32::from_rgb(0x2A, 0x2D, 0x38)),
);
painter.line_segment(
[node_rect.right_bottom(), top_rect.right_bottom()],
Stroke::new(1.0_f32, Color32::from_rgb(0x2A, 0x2D, 0x38)),
);
painter.line_segment(
[node_rect.right_top(), top_rect.right_top()],
Stroke::new(1.0_f32, Color32::from_rgb(0x2A, 0x2D, 0x38)),
);
top_rect
} else {
node_rect
};
painter.rect_filled(target_rect, 0.0, fill);
painter.rect_stroke(
target_rect,
0.0,
Stroke::new(1.0_f32, stroke_col),
StrokeKind::Inside,
);
if sw > 12.0 && sh > 12.0 && sw < 220.0 {
let hatch_step = 7.0;
let hatch_color = Color32::from_rgba_unmultiplied(255, 255, 255, 11);
let clipped = painter.with_clip_rect(target_rect.shrink(1.0));
let span = sw + sh;
let mut d = 0.0;
while d < span {
let p1 = Pos2::new(target_rect.min.x + d, target_rect.min.y);
let p2 = Pos2::new(target_rect.min.x + d - sh, target_rect.max.y);
clipped.line_segment([p1, p2], Stroke::new(1.0_f32, hatch_color));
d += hatch_step;
}
}
if sw > 44.0 && sh > 14.0 {
let title_bar_h = 16.0f32.min(sh);
if sw > 120.0 && sh > 42.0 {
let title_bar =
Rect::from_min_size(target_rect.min, Vec2::new(sw, title_bar_h));
painter.rect_filled(
title_bar,
0.0,
Color32::from_rgba_unmultiplied(15, 16, 22, 165),
);
}
let title = format!(
"{}  ({})",
node.name_str(),
fmt_u64_spaced(node.code_lines)
);
let clipped = painter.with_clip_rect(target_rect.shrink(3.0));
clipped.text(
Pos2::new(target_rect.min.x + 4.0, target_rect.min.y + 2.0),
Align2::LEFT_TOP,
title,
FontId::monospace(10.0),
Color32::from_rgb(0xDC, 0xDF, 0xE8),
);
if sw > 120.0 && sh > 42.0 {
let path_str = node.path_str();
let font_size = (state.zoom * 2.1).clamp(7.5, 12.5);
let code_lines = state.get_cached_lines(&path_str);
let line_h = font_size + 2.5;
let gutter_w = font_size * 2.6;
let mut y_cursor = target_rect.min.y + 18.0;
for (line_idx, line) in code_lines.iter().enumerate() {
if y_cursor + line_h > target_rect.max.y - 2.0 {
break;
}
let num_str = format!("{:>3}", line_idx + 1);
clipped.text(
Pos2::new(target_rect.min.x + 4.0, y_cursor),
Align2::LEFT_TOP,
num_str,
FontId::monospace(font_size * 0.9),
Color32::from_rgb(0x5A, 0x60, 0x70),
);
clipped.text(
Pos2::new(target_rect.min.x + 6.0 + gutter_w, y_cursor),
Align2::LEFT_TOP,
line,
FontId::monospace(font_size),
classify_code_line_color(line),
);
y_cursor += line_h;
}
}
}
}
}
if let Some(target_node) = focus_target {
state.focus_node(&target_node, available);
ui.ctx().request_repaint();
}
state.visible_elements = drawn;
}
