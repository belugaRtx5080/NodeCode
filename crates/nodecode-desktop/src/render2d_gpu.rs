use crate::canvas::ViewportState;
use crate::colormode::{dir_tile_palette, file_tile_palette, node_depth};
use crate::ffi::{FileNode, ProjectIndex};
use crate::glyph_render::{emit_tile_glyphs, MAX_GLYPHS_PER_FRAME};
use crate::gpu_canvas::{density_seed, normalized_color, paint_scene, GpuGlyphInstance};
use crate::gpu_tiles::GpuTileInstance;
use crate::lod::{DrawStats, MAX_FRAME_PRIMITIVES};
use crate::navigation::in_focus_subtree;
use crate::tiles::{child_dir_blocks_top, draw_directory_header};
use egui::{Painter, Pos2, Rect, Vec2};
use std::collections::HashSet;

const QUERY_LIMIT: usize = 4096;
const MAX_SOURCE_TILES: usize = 64;
const MIN_HEADER_W: f32 = 80.0;
const MIN_HEADER_H: f32 = 22.0;

pub fn draw_scene_2d_gpu(
    painter: &Painter,
    rect: Rect,
    index: &ProjectIndex,
    state: &mut ViewportState,
    hover_pos: Option<Pos2>,
    click_pos: Option<Pos2>,
    double_click_pos: Option<Pos2>,
    query_lower: &str,
    has_search: bool,
    stats: &mut DrawStats,
) -> (usize, Option<FileNode>) {
    let nodes = index.nodes_slice();
    let lang_count = index.lang_count.min(index.langs.len());
    let langs = &index.langs[..lang_count];
    let pan = state.pan;
    let zoom = state.zoom;
    let focused_dir = state.focused_dir_idx;
    let mut count = 0usize;
    let mut focus_target: Option<FileNode> = None;
    let mut query_buf = std::mem::take(&mut state.query_buf);
    if query_buf.len() < QUERY_LIMIT {
        query_buf.resize(QUERY_LIMIT, 0);
    }
    let vw = (rect.width() / zoom).max(0.0001);
    let vh = (rect.height() / zoom).max(0.0001);
    let vx = -pan.x / zoom;
    let vy = -pan.y / zoom;
    let found = index.query_visible(vx, vy, vw, vh, zoom, zoom, &mut query_buf);
    query_buf[..found].sort_unstable_by(|&a, &b| {
        let area_a = nodes.get(a as usize).map_or(0.0, |n| n.w * n.h);
        let area_b = nodes.get(b as usize).map_or(0.0, |n| n.w * n.h);
        area_b
            .partial_cmp(&area_a)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.cmp(&b))
    });
    let mut blocked_top: HashSet<usize> = HashSet::new();
    for &raw_idx in &query_buf[..found] {
        let idx = raw_idx as usize;
        if idx == 0 || idx >= nodes.len() {
            continue;
        }
        let node = &nodes[idx];
        if node.is_dir && node.parent_idx != u32::MAX {
            if child_dir_blocks_top(nodes, node.parent_idx, idx, zoom) {
                blocked_top.insert(node.parent_idx as usize);
            }
        }
    }
    let inv_w = 1.0 / rect.width().max(1.0);
    let inv_h = 1.0 / rect.height().max(1.0);
    let px_norm = [inv_w, inv_h];
    let mut instances: Vec<GpuTileInstance> = Vec::new();
    let mut overlays: Vec<usize> = Vec::new();
    for &raw_idx in &query_buf[..found] {
        if stats.exhausted() {
            break;
        }
        let idx = raw_idx as usize;
        if idx == 0 || idx >= nodes.len() || !in_focus_subtree(nodes, idx, focused_dir) {
            continue;
        }
        let node = &nodes[idx];
        let sw = node.w * zoom;
        let sh = node.h * zoom;
        if sw <= 0.0 || sh <= 0.0 {
            continue;
        }
        let sx = rect.min.x + pan.x + node.x * zoom;
        let sy = rect.min.y + pan.y + node.y * zoom;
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
                state.scroll_tree_to_selected = true;
            }
        }
        if let Some(dcp) = double_click_pos {
            if node_rect.contains(dcp) {
                state.selected_node = Some(idx);
                state.scroll_tree_to_selected = true;
                if node.is_dir {
                    state.focused_dir_idx = idx;
                }
                focus_target = Some(*node);
            }
        }
        let selected = state.selected_node == Some(idx);
        let mode = state.color_mode;
        let depth = node_depth(nodes, idx);
        let matches_search = if has_search {
            node.name_str().to_lowercase().contains(query_lower)
        } else {
            true
        };
        let (fill, border) = if node.is_dir {
            let (fill, stroke) = dir_tile_palette(depth, mode, selected, is_hovered);
            (fill, stroke)
        } else {
            let lang_name = langs
                .get(node.lang_idx as usize)
                .map(|l| l.name_str())
                .unwrap_or_else(|| "Other".to_string());
            let (fill, stroke, accent) = file_tile_palette(
                node, &lang_name, mode, depth, selected, is_hovered, matches_search, has_search,
            );
            (fill, if selected { accent } else { stroke })
        };
        if !stats.consume(1) {
            break;
        }
        let pos = [
            ((node_rect.min.x - rect.min.x) * inv_w).clamp(-1.0, 2.0),
            ((node_rect.min.y - rect.min.y) * inv_h).clamp(-1.0, 2.0),
        ];
        let size = [
            (node_rect.width() * inv_w).clamp(0.0, 2.0),
            (node_rect.height() * inv_h).clamp(0.0, 2.0),
        ];
        instances.push(GpuTileInstance {
            pos,
            size,
            color: normalized_color(fill, 0.94),
            border: normalized_color(border, 1.0),
            tile_meta: [
                density_seed(idx, node.bytes, node.total_lines as u64),
                if selected { 1.0 } else { 0.0 },
                if node.is_dir { 1.0 } else { 0.0 },
                0.0,
            ],
            px_norm,
        });
        overlays.push(idx);
        count += 1;
    }
    let mut glyphs: Vec<GpuGlyphInstance> = Vec::new();
    let mut glyph_budget = MAX_GLYPHS_PER_FRAME;
    let mut source_slots = 0usize;
    for &idx in &overlays {
        if glyph_budget == 0 {
            break;
        }
        let node = &nodes[idx];
        if node.is_dir {
            continue;
        }
        let sw = node.w * zoom;
        let sh = node.h * zoom;
        if sw < 8.0 || sh < 5.0 {
            continue;
        }
        let sx = rect.min.x + pan.x + node.x * zoom;
        let sy = rect.min.y + pan.y + node.y * zoom;
        let node_rect = Rect::from_min_size(Pos2::new(sx, sy), Vec2::new(sw, sh));
        if !rect.intersects(node_rect) {
            continue;
        }
        if source_slots >= MAX_SOURCE_TILES {
            continue;
        }
        source_slots += 1;
        let path_str = node.path_str();
        let lines = state.source_cache.lines(&path_str);
        if lines.is_empty() {
            continue;
        }
        let emit = emit_tile_glyphs(
            rect, node_rect, node, zoom, lines, &mut glyphs, &mut glyph_budget,
        );
        stats.glyph_quads += emit.glyphs;
        stats.text_lines += emit.lines;
    }
    paint_scene(painter, rect, instances, glyphs);
    overlays.sort_unstable_by(|&a, &b| {
        let area_a = nodes[a].w * nodes[a].h;
        let area_b = nodes[b].w * nodes[b].h;
        area_b
            .partial_cmp(&area_a)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.cmp(&b))
    });
    let mut header_count = 0usize;
    for &idx in &overlays {
        let node = &nodes[idx];
        if node.is_dir
            && node.w * zoom >= MIN_HEADER_W
            && node.h * zoom >= MIN_HEADER_H
            && !blocked_top.contains(&idx)
        {
            header_count += 1;
        }
    }
    let reserve = (header_count * 3).min(MAX_FRAME_PRIMITIVES / 4);
    let full_limit = stats.limit;
    stats.limit = MAX_FRAME_PRIMITIVES
        .saturating_sub(reserve)
        .max(stats.primitives);
    for &idx in &overlays {
        if stats.exhausted() {
            break;
        }
        let node = &nodes[idx];
        if !node.is_dir {
            continue;
        }
        let sw = node.w * zoom;
        let sh = node.h * zoom;
        if sw < MIN_HEADER_W || sh < MIN_HEADER_H || blocked_top.contains(&idx) {
            continue;
        }
        let sx = rect.min.x + pan.x + node.x * zoom;
        let sy = rect.min.y + pan.y + node.y * zoom;
        let node_rect = Rect::from_min_size(Pos2::new(sx, sy), Vec2::new(sw, sh));
        if !rect.intersects(node_rect) {
            continue;
        }
        if !stats.consume(3) {
            break;
        }
        draw_directory_header(painter, node_rect, sw, sh, zoom, node);
    }
    stats.limit = full_limit;
    state.query_buf = query_buf;
    (count, focus_target)
}
