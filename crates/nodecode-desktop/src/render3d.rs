use crate::blocks3d::{
    draw_dir_floor, draw_file_block, extrusion_h, project_quad, quad_bounds, DirGeom, FileGeom,
};
use crate::camera3d::OrbitCamera;
use crate::canvas::ViewportState;
use crate::codegrid3d::estimate_face_font_size;
use crate::colormode::node_depth;
use crate::ffi::{FileNode, LangStats};
use crate::lod::DrawStats;
use crate::navigation::in_focus_subtree;
use egui::{Painter, Pos2, Rect};
use std::cmp::Ordering;
use std::collections::HashSet;

fn point_in_quad(p: Pos2, q: &[Pos2; 4]) -> bool {
    let mut pos = false;
    let mut neg = false;
    for i in 0..4 {
        let a = q[i];
        let b = q[(i + 1) % 4];
        let cross = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        if cross > 0.01 {
            pos = true;
        } else if cross < -0.01 {
            neg = true;
        }
    }
    !(pos && neg)
}

pub fn draw_scene_3d(
    painter: &Painter,
    viewport: Rect,
    cam: &OrbitCamera,
    nodes: &[FileNode],
    langs: &[LangStats],
    state: &mut ViewportState,
    hover_pos: Option<Pos2>,
    click_pos: Option<Pos2>,
    double_click_pos: Option<Pos2>,
    query_lower: &str,
    has_search: bool,
    stats: &mut DrawStats,
) -> (usize, Option<FileNode>) {
    let mut dirs: Vec<DirGeom> = Vec::new();
    let mut files: Vec<FileGeom> = Vec::new();
    let mut blocked_top: HashSet<usize> = HashSet::new();
    for (idx, node) in nodes.iter().enumerate() {
        if idx == 0 || node.w <= 0.0 || node.h <= 0.0 {
            continue;
        }
        if node.is_dir && node.parent_idx != u32::MAX
            && crate::tiles::child_dir_blocks_top(nodes, node.parent_idx, idx, 1.0)
        {
            blocked_top.insert(node.parent_idx as usize);
        }
        if !in_focus_subtree(nodes, idx, state.focused_dir_idx) {
            continue;
        }
        let x0 = node.x;
        let z0 = node.y;
        let x1 = node.x + node.w;
        let z1 = node.y + node.h;
        if node.is_dir {
            if let Some(quad) = project_quad(cam, x0, z0, x1, z1, 0.0) {
                let bounds = quad_bounds(&quad);
                if viewport.intersects(bounds) {
                    dirs.push(DirGeom { idx, quad, bounds });
                }
            }
        } else {
            let height = extrusion_h(node);
            if let (Some(base), Some(top)) = (
                project_quad(cam, x0, z0, x1, z1, 0.0),
                project_quad(cam, x0, z0, x1, z1, height),
            ) {
                let mid_x = node.x + node.w * 0.5;
                let mid_z = node.y + node.h * 0.5;
                let distance = cam.distance_to(mid_x, height * 0.5, mid_z);
                let top_bounds = quad_bounds(&top);
                let bounds = quad_bounds(&base).union(top_bounds);
                if viewport.intersects(bounds) {
                    files.push(FileGeom {
                        idx,
                        distance,
                        base,
                        top,
                        bounds,
                        top_bounds,
                        height,
                    });
                }
            }
        }
    }
    dirs.sort_by_key(|d| d.idx);
    files.sort_by(|a, b| b.distance.partial_cmp(&a.distance).unwrap_or(Ordering::Equal));

    let mut hovered_idx: Option<usize> = None;
    let mut clicked_idx: Option<usize> = None;
    let mut double_idx: Option<usize> = None;
    for g in files.iter().rev() {
        if let Some(hp) = hover_pos {
            if hovered_idx.is_none() && g.bounds.contains(hp) {
                hovered_idx = Some(g.idx);
            }
        }
        if let Some(cp) = click_pos {
            if clicked_idx.is_none() && g.bounds.contains(cp) {
                clicked_idx = Some(g.idx);
            }
        }
        if let Some(dp) = double_click_pos {
            if double_idx.is_none() && g.bounds.contains(dp) {
                double_idx = Some(g.idx);
            }
        }
    }
    for g in dirs.iter().rev() {
        if let Some(hp) = hover_pos {
            if hovered_idx.is_none() && point_in_quad(hp, &g.quad) {
                hovered_idx = Some(g.idx);
            }
        }
        if let Some(cp) = click_pos {
            if clicked_idx.is_none() && point_in_quad(cp, &g.quad) {
                clicked_idx = Some(g.idx);
            }
        }
        if let Some(dp) = double_click_pos {
            if double_idx.is_none() && point_in_quad(dp, &g.quad) {
                double_idx = Some(g.idx);
            }
        }
    }
    state.hovered_node = hovered_idx;
    if let Some(i) = clicked_idx {
        state.selected_node = Some(i);
        state.scroll_tree_to_selected = true;
    }
    if let Some(i) = double_idx {
        state.selected_node = Some(i);
        state.scroll_tree_to_selected = true;
        if nodes.get(i).map(|n| n.is_dir).unwrap_or(false) {
            state.focused_dir_idx = i;
        }
    }
    let mode = state.color_mode;
    let mut drawn = 0usize;
    for g in &dirs {
        if !stats.consume(5) {
            break;
        }
        let node = &nodes[g.idx];
        let selected = state.selected_node == Some(g.idx);
        let hovered = state.hovered_node == Some(g.idx);
        let depth = node_depth(nodes, g.idx);
        let show_label = !blocked_top.contains(&g.idx);
        draw_dir_floor(painter, g, node, selected, hovered, mode, depth, show_label);
        drawn += 1;
    }
    for g in &files {
        if !stats.consume(7) {
            break;
        }
        let node = &nodes[g.idx];
        let selected = state.selected_node == Some(g.idx);
        let hovered = state.hovered_node == Some(g.idx);
        let lang_name = langs
            .get(node.lang_idx as usize)
            .map(|l| l.name_str())
            .unwrap_or_else(|| "Other".to_string());
        let matches_search = if has_search {
            node.name_str().to_lowercase().contains(query_lower)
        } else {
            true
        };
        let depth = node_depth(nodes, g.idx);
        let edge_u = ((g.top[1] - g.top[0]).length() + (g.top[2] - g.top[3]).length()) * 0.5;
        let edge_v = ((g.top[3] - g.top[0]).length() + (g.top[2] - g.top[1]).length()) * 0.5;
        let want_source = g.top_bounds.width() >= 90.0
            && g.top_bounds.height() >= 24.0
            && estimate_face_font_size(node, edge_u, edge_v) >= 6.0;
        let lines: &[String] = if want_source {
            let path_str = node.path_str();
            state.source_cache.lines(&path_str)
        } else {
            &[]
        };
        draw_file_block(
            painter,
            cam,
            g,
            node,
            &lang_name,
            selected,
            hovered,
            matches_search,
            has_search,
            mode,
            depth,
            lines,
            stats,
        );
        drawn += 1;
    }
    let focus_target = double_idx.and_then(|i| nodes.get(i).copied());
    (drawn, focus_target)
}
