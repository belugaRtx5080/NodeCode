use crate::canvas::{cached_lines, ViewportState};
use crate::ffi::{FileNode, LangStats};
use crate::lod::DrawStats;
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
    for (idx, node) in nodes.iter().enumerate() {
        if idx == 0 {
            continue;
        }
        let sw = node.w * zoom;
        let sh = node.h * zoom;
        if sw < 1.2 || sh < 1.2 {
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
            }
        }
        if let Some(dcp) = double_click_pos {
            if node_rect.contains(dcp) {
                state.selected_node = Some(idx);
                focus_target = Some(*node);
            }
        }
        let selected = state.selected_node == Some(idx);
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
            );
            continue;
        }
        let lang_name = langs
            .get(node.lang_idx as usize)
            .map(|l| l.name_str())
            .unwrap_or_else(|| "Other".to_string());
        let path_str = node.path_str();
        let code_lines = cached_lines(&mut state.file_cache, &path_str);
        draw_file_tile(
            painter,
            node_rect,
            sw,
            sh,
            node,
            &lang_name,
            selected,
            is_hovered,
            matches_search,
            has_search,
            code_lines,
            stats,
        );
    }
    (count, focus_target)
}
