use crate::app::{in_focus_subtree, App, TileHit};
use crate::camera::Camera;
use crate::ffi::{fmt_size_spaced, FileNode};
use crate::source::cached_lines;
use crate::theme::BG_VIEW;
use crate::tile_render::{
    ascii_label, default_tint, draw_dir_box, draw_file_tile, fill_rect, language_tint,
};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use std::collections::HashMap;

struct MapRenderer<'a> {
    buf: &'a mut Buffer,
    clip: Rect,
    nodes: &'a [FileNode],
    has_match: &'a [bool],
    has_filter: bool,
    lang_colors: &'a [Color],
    selected: usize,
    root_path: &'a str,
    tiles: Vec<TileHit>,
    camera: Camera,
    source_cache: &'a mut HashMap<String, Vec<String>>,
}

fn map_world_rect(x: f32, y: f32, w: f32, h: f32, clip: Rect, camera: &Camera) -> Option<Rect> {
    let (vx, vy, vw, vh) = camera.view_rect();
    if vw <= 0.0 || vh <= 0.0 {
        return None;
    }
    let cw = clip.width as f32;
    let ch = clip.height as f32;
    let sx0 = clip.x as f32 + ((x - vx) / vw) * cw;
    let sy0 = clip.y as f32 + ((y - vy) / vh) * ch;
    let sx1 = clip.x as f32 + ((x + w - vx) / vw) * cw;
    let sy1 = clip.y as f32 + ((y + h - vy) / vh) * ch;
    let left = sx0.max(clip.x as f32).min(clip.right() as f32).round() as u16;
    let right = sx1.max(clip.x as f32).min(clip.right() as f32).round() as u16;
    let top = sy0.max(clip.y as f32).min(clip.bottom() as f32).round() as u16;
    let bottom = sy1.max(clip.y as f32).min(clip.bottom() as f32).round() as u16;
    if right <= left || bottom <= top {
        return None;
    }
    Some(Rect::new(left, top, right - left, bottom - top))
}

impl<'a> MapRenderer<'a> {
    fn dir_label(&self, idx: usize) -> String {
        let node = &self.nodes[idx];
        let name = if idx == 0 {
            let trimmed = self.root_path.trim_end_matches('/');
            trimmed
                .rsplit('/')
                .next()
                .filter(|s| !s.is_empty())
                .unwrap_or(self.root_path)
                .to_string()
        } else {
            node.name_str()
        };
        format!(" {}/ {} ", ascii_label(&name), fmt_size_spaced(node.bytes))
    }

    fn allowed(&self, idx: usize) -> bool {
        !self.has_filter || self.has_match.get(idx).copied().unwrap_or(false)
    }

    fn render_node(&mut self, idx: usize) {
        if idx >= self.nodes.len() || !self.allowed(idx) {
            return;
        }
        if self.nodes[idx].is_dir {
            self.render_dir(idx);
        } else {
            self.render_file(idx);
        }
    }

    fn render_dir(&mut self, idx: usize) {
        let node = self.nodes[idx];
        let Some(rect) = map_world_rect(node.x, node.y, node.w, node.h, self.clip, &self.camera)
        else {
            return;
        };
        let selected = idx == self.selected;
        let label = self.dir_label(idx);
        draw_dir_box(self.buf, self.clip, rect, &label, selected);
        let hit = if rect.height >= 2 {
            Rect::new(rect.x, rect.y, rect.width, 1)
        } else {
            rect
        };
        self.tiles.push(TileHit {
            node_idx: idx,
            rect: hit,
        });
    }

    fn render_file(&mut self, idx: usize) {
        let node = self.nodes[idx];
        let Some(rect) = map_world_rect(node.x, node.y, node.w, node.h, self.clip, &self.camera)
        else {
            return;
        };
        let selected = idx == self.selected;
        let tint = self
            .lang_colors
            .get(node.lang_idx as usize)
            .copied()
            .unwrap_or_else(default_tint);
        let header = format!(
            " {} {} ",
            ascii_label(&node.name_str()),
            fmt_size_spaced(node.bytes)
        );
        let wants_source =
            (self.camera.zoom >= 1.8 || selected) && rect.width >= 14 && rect.height >= 5;
        let path = node.path_str();
        let lines: &[String] = if wants_source {
            cached_lines(self.source_cache, &path)
        } else {
            &[]
        };
        draw_file_tile(
            self.buf,
            self.clip,
            rect,
            &header,
            tint,
            selected,
            self.camera.zoom,
            &node,
            lines,
        );
        self.tiles.push(TileHit {
            node_idx: idx,
            rect,
        });
    }

}

pub fn draw_map(buf: &mut Buffer, area: Rect, app: &mut App) {
    app.tiles.clear();
    if area.width == 0 || area.height == 0 {
        return;
    }
    fill_rect(
        buf,
        area,
        area,
        ' ',
        Style::default().fg(BG_VIEW).bg(BG_VIEW),
    );
    if area.width < 2 || area.height < 2 {
        return;
    }
    let nodes = app.index.nodes_slice();
    if nodes.is_empty() {
        return;
    }
    let focused = app.focused_dir.min(nodes.len() - 1);
    let has_filter = !app.search_query.trim().is_empty();
    let mut has_match: Vec<bool> = Vec::new();
    if has_filter {
        has_match = vec![false; nodes.len()];
        for (i, value) in app.matched.iter().enumerate().take(nodes.len()) {
            has_match[i] = *value;
        }
        for i in (1..nodes.len()).rev() {
            if has_match[i] {
                let parent = nodes[i].parent_idx as usize;
                if parent < i {
                    has_match[parent] = true;
                }
            }
        }
    }
    if has_filter && !has_match.get(focused).copied().unwrap_or(false) {
        return;
    }
    let (vx, vy, vw, vh) = app.camera.view_rect();
    if vw <= 0.0 || vh <= 0.0 {
        return;
    }
    let scale_x = area.width as f32 / vw;
    let scale_y = area.height as f32 / vh;
    let mut query_buf = std::mem::take(&mut app.query_buf);
    if query_buf.len() < 4096 {
        query_buf.resize(4096, 0);
    }
    let found = app
        .index
        .query_visible(vx, vy, vw, vh, scale_x, scale_y, &mut query_buf);
    let mut candidates: Vec<usize> = Vec::with_capacity(found + 1);
    for &raw in &query_buf[..found] {
        let idx = raw as usize;
        if idx == 0 || idx >= nodes.len() {
            continue;
        }
        if !in_focus_subtree(nodes, idx, focused) {
            continue;
        }
        if has_filter && !has_match.get(idx).copied().unwrap_or(false) {
            continue;
        }
        candidates.push(idx);
    }
    if !candidates.contains(&focused) && in_focus_subtree(nodes, focused, focused) {
        candidates.push(focused);
    }
    candidates.sort_unstable();
    let tiles = {
        let lang_end = app.index.lang_count.min(app.index.langs.len());
        let lang_colors: Vec<Color> = app.index.langs[..lang_end]
            .iter()
            .map(|lang| language_tint(&lang.name_str()))
            .collect();
        let mut renderer = MapRenderer {
            buf,
            clip: area,
            nodes,
            has_match: &has_match,
            has_filter,
            lang_colors: &lang_colors,
            selected: app.selected_node,
            root_path: &app.root_path,
            tiles: Vec::new(),
            camera: app.camera,
            source_cache: &mut app.source_cache,
        };
        for idx in candidates {
            renderer.render_node(idx);
        }
        renderer.tiles
    };
    app.query_buf = query_buf;
    app.tiles = tiles;
}
