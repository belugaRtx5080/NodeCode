use crate::canvas::ViewportState;
use crate::codegrid::estimate_font_size;
use crate::colormode::node_depth;
use crate::ffi::{FileNode, LangStats};
use crate::lod::{draw_placeholder, DrawStats, MIN_VISIBLE_PX};
use crate::navigation::in_focus_subtree;
use crate::tiles::{draw_directory_tile, draw_file_tile};
use egui::{Painter, Pos2, Rect, Vec2};

pub fn draw_scene_2d(
    painter: &Painter,
    rect: Rect,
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
    let pan = state.pan;
    let zoom = state.zoom;
    let mut count = 0usize;
    let mut focus_target: Option<FileNode> = None;
    let focused_dir = state.focused_dir_idx;
    for (idx, node) in nodes.iter().enumerate() {
        if idx == 0 {
            continue;
        }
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
            if sw < MIN_VISIBLE_PX || sh < MIN_VISIBLE_PX {
                let selected = state.selected_node == Some(idx);
                draw_placeholder(painter, node_rect, selected);
            }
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
        count += 1;
        let matches_search = if has_search {
            node.name_str().to_lowercase().contains(query_lower)
        } else {
            true
        };
        if node.is_dir {
            draw_directory_tile(
                painter,
                node_rect,
                sw,
                sh,
                zoom,
                selected,
                is_hovered,
                node,
                mode,
                depth,
            );
            continue;
        }
        let lang_name = langs
            .get(node.lang_idx as usize)
            .map(|l| l.name_str())
            .unwrap_or_else(|| "Other".to_string());
        let inset = 2.0 * zoom;
        let content = Rect::from_min_size(
            Pos2::new(inset, inset),
            Vec2::new((sw - inset * 2.0).max(0.0), (sh - inset * 2.0).max(0.0)),
        );
        let want_source = sw >= 90.0
            && sh >= 24.0
            && estimate_font_size(node, zoom, content) >= 6.0;
        let code_lines: &[String] = if want_source {
            let path_str = node.path_str();
            state.source_cache.lines(&path_str)
        } else {
            &[]
        };
        draw_file_tile(
            painter,
            node_rect,
            sw,
            sh,
            zoom,
            node,
            &lang_name,
            selected,
            is_hovered,
            matches_search,
            has_search,
            mode,
            depth,
            code_lines,
            stats,
        );
    }
    (count, focus_target)
}
