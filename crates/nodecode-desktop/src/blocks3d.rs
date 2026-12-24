use crate::camera3d::OrbitCamera;
use crate::colormode::{dir_tile_palette, file_tile_palette, ColorMode};
use crate::ffi::{fmt_u64_spaced, FileNode};
use crate::codegrid3d::draw_code_grid_3d;
use crate::lod::{DrawStats, MIN_VISIBLE_PX};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke};

pub struct DirGeom {
    pub idx: usize,
    pub quad: [Pos2; 4],
    pub bounds: Rect,
}

pub struct FileGeom {
    pub idx: usize,
    pub distance: f32,
    pub base: [Pos2; 4],
    pub top: [Pos2; 4],
    pub bounds: Rect,
    pub top_bounds: Rect,
    pub height: f32,
}

pub fn quad_bounds(q: &[Pos2; 4]) -> Rect {
    Rect::from_points(q)
}

pub fn project_quad(
    cam: &OrbitCamera,
    x0: f32,
    z0: f32,
    x1: f32,
    z1: f32,
    height: f32,
) -> Option<[Pos2; 4]> {
    let corners = [(x0, z0), (x1, z0), (x1, z1), (x0, z1)];
    let mut out = [Pos2::ZERO; 4];
    for (i, (x, z)) in corners.iter().enumerate() {
        let (p, _) = cam.project(*x, height, *z)?;
        out[i] = p;
    }
    Some(out)
}

pub fn extrusion_h(node: &FileNode) -> f32 {
    ((node.code_lines as f32).sqrt() * 2.2).clamp(4.0, 96.0)
}

fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t).round() as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t).round() as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t).round() as u8,
    )
}

fn draw_quad(painter: &Painter, mut pts: [Pos2; 4], fill: Color32, stroke: Stroke) {
    let mut area = 0.0f32;
    for i in 0..4 {
        let a = pts[i];
        let b = pts[(i + 1) % 4];
        area += a.x * b.y - b.x * a.y;
    }
    if area < 0.0 {
        pts.swap(1, 3);
    }
    painter.add(Shape::convex_polygon(pts.to_vec(), fill, stroke));
}

pub fn draw_dir_floor(
    painter: &Painter,
    g: &DirGeom,
    node: &FileNode,
    selected: bool,
    hovered: bool,
    mode: ColorMode,
    depth: usize,
    show_label: bool,
) {
    let (fill, stroke_col) = if mode == ColorMode::Depth {
        let (base_fill, base_stroke) = dir_tile_palette(depth, mode, selected, hovered);
        let alpha = if selected {
            210
        } else if hovered {
            190
        } else {
            170
        };
        (
            Color32::from_rgba_unmultiplied(base_fill.r(), base_fill.g(), base_fill.b(), alpha),
            base_stroke,
        )
    } else {
        let fill = if selected {
            Color32::from_rgba_unmultiplied(0x22, 0x25, 0x31, 210)
        } else if hovered {
            Color32::from_rgba_unmultiplied(0x1C, 0x1F, 0x29, 190)
        } else {
            Color32::from_rgba_unmultiplied(0x14, 0x16, 0x1E, 170)
        };
        let stroke_col = if selected {
            Color32::from_rgb(0x56, 0x60, 0x78)
        } else if hovered {
            Color32::from_rgb(0x3A, 0x40, 0x50)
        } else {
            Color32::from_rgb(0x26, 0x29, 0x34)
        };
        (fill, stroke_col)
    };
    draw_quad(painter, g.quad, fill, Stroke::new(1.0_f32, stroke_col));
    if show_label && g.bounds.width() >= 80.0 && g.bounds.height() >= 22.0 {
        let total_loc = node.code_lines + node.comment_lines + node.blank_lines;
        let label = format!("{}  |  {} loc", node.name_str(), fmt_u64_spaced(total_loc));
        let clip = g.bounds.intersect(painter.clip_rect());
        painter.with_clip_rect(clip).text(
            Pos2::new(g.bounds.min.x + 4.0, g.bounds.min.y + 2.0),
            Align2::LEFT_TOP,
            label,
            FontId::monospace(9.5),
            Color32::from_rgb(0xAF, 0xB5, 0xC6),
        );
    }
}

pub fn draw_file_block(
    painter: &Painter,
    cam: &OrbitCamera,
    g: &FileGeom,
    node: &FileNode,
    lang_name: &str,
    selected: bool,
    hovered: bool,
    matches_search: bool,
    has_search: bool,
    mode: ColorMode,
    depth: usize,
    lines: &[String],
    stats: &mut DrawStats,
) {
    let (fill, stroke_col, accent) = file_tile_palette(
        node,
        lang_name,
        mode,
        depth,
        selected,
        hovered,
        matches_search,
        has_search,
    );
    let wall_base = blend(fill, Color32::from_rgb(0x35, 0x3A, 0x4C), 0.40);
    let wall_dark = blend(wall_base, Color32::from_rgb(0x07, 0x08, 0x0C), 0.68);
    let wall_lit = blend(wall_base, Color32::from_rgb(0x60, 0x68, 0x84), 0.20);
    let light = [-0.38f32, 0.82, -0.43];
    let shade = |nx: f32, nz: f32| -> Color32 {
        let diffuse = (nx * light[0] + nz * light[2]).max(0.0);
        let facing = (nx * cam.cam_dir[0] + nz * cam.cam_dir[2]).max(0.0);
        let level = (0.26 + 0.48 * diffuse + 0.26 * facing).clamp(0.0, 1.0);
        blend(wall_dark, wall_lit, level)
    };
    let edge = Stroke::new(1.0_f32, Color32::from_rgb(0x1E, 0x21, 0x2B));
    if cam.visible_face(-1.0, 0.0) {
        draw_quad(
            painter,
            [g.top[0], g.top[3], g.base[3], g.base[0]],
            shade(-1.0, 0.0),
            edge,
        );
    }
    if cam.visible_face(1.0, 0.0) {
        draw_quad(
            painter,
            [g.top[1], g.top[2], g.base[2], g.base[1]],
            shade(1.0, 0.0),
            edge,
        );
    }
    if cam.visible_face(0.0, -1.0) {
        draw_quad(
            painter,
            [g.top[0], g.top[1], g.base[1], g.base[0]],
            shade(0.0, -1.0),
            edge,
        );
    }
    if cam.visible_face(0.0, 1.0) {
        draw_quad(
            painter,
            [g.top[3], g.top[2], g.base[2], g.base[3]],
            shade(0.0, 1.0),
            edge,
        );
    }
    let top_fill = blend(fill, Color32::from_rgb(0x30, 0x34, 0x44), 0.28);
    let top_stroke = if selected {
        blend(accent, Color32::from_rgb(0xE6, 0xE8, 0xF0), 0.35)
    } else {
        stroke_col
    };
    draw_quad(painter, g.top, top_fill, Stroke::new(1.0_f32, top_stroke));
    if g.top_bounds.width() < MIN_VISIBLE_PX * 2.0 || g.top_bounds.height() < MIN_VISIBLE_PX * 2.0 {
        return;
    }
    let edge_u = ((g.top[1] - g.top[0]).length() + (g.top[2] - g.top[3]).length()) * 0.5;
    let edge_v = ((g.top[3] - g.top[0]).length() + (g.top[2] - g.top[1]).length()) * 0.5;
    let project = |u: f32, v: f32| {
        let wx = node.x + u * node.w;
        let wz = node.y + v * node.h;
        cam.project(wx, g.height, wz).map(|(p, _)| p)
    };
    draw_code_grid_3d(
        painter,
        g.top_bounds,
        node,
        lines,
        edge_u,
        edge_v,
        project,
        stats,
    );
}
