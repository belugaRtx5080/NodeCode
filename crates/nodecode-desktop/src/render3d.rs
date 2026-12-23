use crate::blocks3d::{
    draw_dir_floor, draw_file_block, extrude_height, project_quad, quad_bounds, DirGeom, FileGeom,
};
use crate::camera3d::OrbitCamera;
use crate::canvas::{cached_lines, ViewportState};
use crate::ffi::{FileNode, LangStats};
use crate::lod::DrawStats;
use egui::{Painter, Pos2, Rect};
use std::cmp::Ordering;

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
    for (idx, node) in nodes.iter().enumerate() {
        if idx == 0 || node.w <= 0.0 || node.h <= 0.0 {
            continue;
        }
        let x0 = node.x;
        let y0 = node.y;
        let x1 = node.x + node.w;
        let y1 = node.y + node.h;
        if node.is_dir {
            if let Some((quad, depth)) = project_quad(cam, x0, y0, x1, y1, 0.0) {
                let bounds = quad_bounds(&quad);
                if viewport.intersects(bounds) {
                    dirs.push(DirGeom {
                        idx,
                        depth,
                        quad,
                        bounds,
                    });
                }
            }
        } else {
            let height = extrude_height(node);
            if let (Some((base, d0)), Some((top, d1))) = (
                project_quad(cam, x0, y0, x1, y1, 0.0),
                project_quad(cam, x0, y0, x1, y1, height),
            ) {
                let mid_x = node.x + node.w * 0.5;
                let mid_y = node.y + node.h * 0.5;
                let depth = cam
                    .project(mid_x, mid_y, height * 0.5)
                    .map(|(_, d)| d)
                    .unwrap_or((d0 + d1) * 0.5);
                let top_bounds = quad_bounds(&top);
                let bounds = quad_bounds(&base).union(top_bounds);
                if viewport.intersects(bounds) {
                    files.push(FileGeom {
                        idx,
                        depth,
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
    dirs.sort_by(|a, b| b.depth.partial_cmp(&a.depth).unwrap_or(Ordering::Equal));
    files.sort_by(|a, b| b.depth.partial_cmp(&a.depth).unwrap_or(Ordering::Equal));

    let mut hovered_idx: Option<usize> = None;
    let mut clicked_idx: Option<usize> = None;
    let mut double_idx: Option<usize> = None;
    for g in &dirs {
        if let Some(hp) = hover_pos {
            if point_in_quad(hp, &g.quad) {
                hovered_idx = Some(g.idx);
            }
        }
        if let Some(cp) = click_pos {
            if point_in_quad(cp, &g.quad) {
                clicked_idx = Some(g.idx);
            }
        }
        if let Some(dp) = double_click_pos {
            if point_in_quad(dp, &g.quad) {
                double_idx = Some(g.idx);
            }
        }
    }
    for g in &files {
        if let Some(hp) = hover_pos {
            if g.bounds.contains(hp) {
                hovered_idx = Some(g.idx);
            }
        }
        if let Some(cp) = click_pos {
            if g.bounds.contains(cp) {
                clicked_idx = Some(g.idx);
            }
        }
        if let Some(dp) = double_click_pos {
            if g.bounds.contains(dp) {
                double_idx = Some(g.idx);
            }
        }
    }
    state.hovered_node = hovered_idx;
    if let Some(i) = clicked_idx {
        state.selected_node = Some(i);
    }
    if let Some(i) = double_idx {
        state.selected_node = Some(i);
    }
    let mut drawn = 0usize;
    for g in &dirs {
        let node = &nodes[g.idx];
        let selected = state.selected_node == Some(g.idx);
        let hovered = state.hovered_node == Some(g.idx);
        draw_dir_floor(painter, g, node, selected, hovered);
        drawn += 1;
    }
    for g in &files {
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
        let path_str = node.path_str();
        let lines = cached_lines(&mut state.file_cache, &path_str);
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
            lines,
            stats,
        );
        drawn += 1;
    }
    let focus_target = double_idx.and_then(|i| nodes.get(i).copied());
    (drawn, focus_target)
}
