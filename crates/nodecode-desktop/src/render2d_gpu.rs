use crate::canvas::ViewportState;
use crate::code_overlay::draw_medium_strips;
use crate::codegrid::{draw_text_overlay, estimate_font_size};
use crate::colormode::{dir_tile_palette, file_tile_palette, node_depth};
use crate::ffi::{FileNode, ProjectIndex};
use crate::gpu_canvas::{density_seed, normalized_color, paint_instances, GpuTileInstance};
use crate::lod::{DrawStats, MAX_FRAME_PRIMITIVES};
use crate::navigation::in_focus_subtree;
use crate::tiles::draw_directory_header;
use egui::{Painter, Pos2, Rect, Vec2};

const QUERY_LIMIT: usize = 4096;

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
        let fill = if node.is_dir {
            dir_tile_palette(depth, mode, selected, is_hovered).0
        } else {
            let lang_name = langs
                .get(node.lang_idx as usize)
                .map(|l| l.name_str())
                .unwrap_or_else(|| "Other".to_string());
            file_tile_palette(
                node,
                &lang_name,
                mode,
                depth,
                selected,
                is_hovered,
                matches_search,
                has_search,
            )
            .0
        };
        if !stats.consume(1) {
            break;
        }
        let pos = [
            ((node_rect.min.x - rect.min.x) / rect.width()).clamp(-1.0, 2.0),
            ((node_rect.min.y - rect.min.y) / rect.height()).clamp(-1.0, 2.0),
        ];
        let size = [
            (node_rect.width() / rect.width()).clamp(0.0, 2.0),
            (node_rect.height() / rect.height()).clamp(0.0, 2.0),
        ];
        instances.push(GpuTileInstance {
            pos,
            size,
            color: normalized_color(fill, 0.90),
            density_seed: density_seed(idx, node.bytes, node.total_lines as u64),
            selected: if selected { 1.0 } else { 0.0 },
        });
        overlays.push(idx);
        count += 1;
        stats.code_strips += 4;
    }
    paint_instances(painter, rect, instances);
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
        if node.is_dir && node.w * zoom >= 48.0 && node.h * zoom >= 16.0 {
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
        if node.is_dir {
            continue;
        }
        let sw = node.w * zoom;
        let sh = node.h * zoom;
        if sw <= 1.0 || sh <= 1.0 {
            continue;
        }
        let sx = rect.min.x + pan.x + node.x * zoom;
        let sy = rect.min.y + pan.y + node.y * zoom;
        let node_rect = Rect::from_min_size(Pos2::new(sx, sy), Vec2::new(sw, sh));
        if !rect.intersects(node_rect) {
            continue;
        }
        let inset = 2.0 * zoom;
        let content = Rect::from_min_size(
            node_rect.min + Vec2::splat(inset),
            Vec2::new((sw - inset * 2.0).max(0.0), (sh - inset * 2.0).max(0.0)),
        );
        if content.width() <= 1.0 || content.height() <= 1.0 {
            continue;
        }
        let font_size = estimate_font_size(node, zoom, content);
        if font_size >= 6.0 && sw >= 64.0 {
            let path_str = node.path_str();
            let lines = state.source_cache.lines(&path_str);
            if !lines.is_empty() {
                draw_text_overlay(painter, content, node, zoom, lines, stats);
            } else {
                draw_medium_strips(painter, content, node, zoom, None, stats);
            }
        } else if font_size < 6.0 && sw >= 18.0 && sh >= 12.0 {
            let resident = if state.source_cache.len() > 0 {
                let path_str = node.path_str();
                state.source_cache.peek(&path_str)
            } else {
                None
            };
            draw_medium_strips(painter, content, node, zoom, resident, stats);
        }
    }
    stats.limit = full_limit;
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
        if sw < 48.0 || sh < 16.0 {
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
    state.query_buf = query_buf;
    (count, focus_target)
}
