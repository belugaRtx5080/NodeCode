use crate::canvas::ViewportState;
use crate::colormode::node_depth;
use crate::ffi::{FileNode, ProjectIndex};
use crate::lod::DrawStats;
use crate::navigation::in_focus_subtree;
use crate::tiles::{child_dir_blocks_top, draw_directory_tile, draw_file_tile};
use std::collections::HashSet;
use egui::{Painter, Pos2, Rect, Vec2};

const QUERY_LIMIT: usize = 4096;
const MAX_SOURCE_TILES: usize = 64;

pub fn draw_scene_2d(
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
    if state.gpu_enabled {
        return crate::render2d_gpu::draw_scene_2d_gpu(
            painter,
            rect,
            index,
            state,
            hover_pos,
            click_pos,
            double_click_pos,
            query_lower,
            has_search,
            stats,
        );
    }
    let nodes = index.nodes_slice();
    let lang_count = index.lang_count.min(index.langs.len());
    let langs = &index.langs[..lang_count];
    let pan = state.pan;
    let zoom = state.zoom;
    let mut count = 0usize;
    let mut focus_target: Option<FileNode> = None;
    let focused_dir = state.focused_dir_idx;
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
    let mut source_slots = 0usize;
    for &raw_idx in &query_buf[..found] {
        if stats.exhausted() {
            break;
        }
        let idx = raw_idx as usize;
        if idx == 0 || idx >= nodes.len() {
            continue;
        }
        let node = &nodes[idx];
        if !in_focus_subtree(nodes, idx, focused_dir) {
            continue;
        }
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
        if node.is_dir {
            if !stats.consume(4) {
                break;
            }
            count += 1;
            let show_label = !blocked_top.contains(&idx);
            draw_directory_tile(
                painter, node_rect, sw, sh, zoom, selected, is_hovered, node, show_label, mode,
                depth,
            );
            continue;
        }
        if !stats.consume(3) {
            break;
        }
        let lang_name = langs
            .get(node.lang_idx as usize)
            .map(|l| l.name_str())
            .unwrap_or_else(|| "Other".to_string());
        let code_lines: &[String] = if sw >= 8.0 && sh >= 5.0 && source_slots < MAX_SOURCE_TILES {
            source_slots += 1;
            let path_str = node.path_str();
            state.source_cache.lines(&path_str)
        } else {
            &[]
        };
        count += 1;
        draw_file_tile(
            painter, node_rect, sw, sh, zoom, node, &lang_name, selected, is_hovered,
            matches_search, has_search, mode, depth, code_lines, stats,
        );
    }
    state.query_buf = query_buf;
    (count, focus_target)
}
