use crate::app::{App, TileHit};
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
    matched: &'a [bool],
    has_match: Vec<bool>,
    first_child: &'a [usize],
    next_sibling: &'a [usize],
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

    fn render_focus(&mut self, focused: usize) {
        if !self.has_match.get(focused).copied().unwrap_or(false) {
            return;
        }
        self.render_dir(focused, 0);
    }

    fn render_dir(&mut self, idx: usize, depth: usize) {
        if depth > 64 {
            return;
        }
        let node = self.nodes[idx];
        let Some(rect) = map_world_rect(node.x, node.y, node.w, node.h, self.clip, &self.camera)
        else {
            return;
        };
        let selected = idx == self.selected;
        let label = self.dir_label(idx);
        let matched = self.matched.get(idx).copied().unwrap_or(false);
        let inner = draw_dir_box(self.buf, self.clip, rect, &label, selected);
        if matched {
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
        if inner.is_some() {
            self.render_children(idx, depth + 1);
        }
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

    fn render_children(&mut self, parent: usize, depth: usize) {
        let mut child = self.first_child.get(parent).copied().unwrap_or(usize::MAX);
        while child != usize::MAX {
            let next = self.next_sibling.get(child).copied().unwrap_or(usize::MAX);
            if self.has_match.get(child).copied().unwrap_or(false) {
                let is_dir = self.nodes[child].is_dir;
                if is_dir {
                    self.render_dir(child, depth);
                } else {
                    self.render_file(child);
                }
            }
            child = next;
        }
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
    let tiles = {
        let matched = &app.matched;
        let mut has_match = vec![false; nodes.len()];
        for (i, value) in matched.iter().enumerate().take(nodes.len()) {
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
        let lang_end = app.index.lang_count.min(app.index.langs.len());
        let lang_colors: Vec<Color> = app.index.langs[..lang_end]
            .iter()
            .map(|lang| language_tint(&lang.name_str()))
            .collect();
        let mut renderer = MapRenderer {
            buf,
            clip: area,
            nodes,
            matched,
            has_match,
            first_child: &app.first_child,
            next_sibling: &app.next_sibling,
            lang_colors: &lang_colors,
            selected: app.selected_node,
            root_path: &app.root_path,
            tiles: Vec::new(),
            camera: app.camera,
            source_cache: &mut app.source_cache,
        };
        renderer.render_focus(focused);
        renderer.tiles
    };
    app.tiles = tiles;
}
