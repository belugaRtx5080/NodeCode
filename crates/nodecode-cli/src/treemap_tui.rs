use crate::app::{App, TileHit};
use crate::ffi::{fmt_size_spaced, FileNode};
use crate::theme::BG_VIEW;
use crate::tile_render::{
    ascii_label, content_box, default_tint, draw_dir_box, draw_file_tile, fill_rect,
    language_tint, map_child_rect, SrcBox,
};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};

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
        let selected = focused == self.selected;
        let label = self.dir_label(focused);
        let matched = self.matched.get(focused).copied().unwrap_or(false);
        let inner = draw_dir_box(self.buf, self.clip, self.clip, &label, selected);
        if matched {
            let hit = if self.clip.height >= 2 {
                Rect::new(self.clip.x, self.clip.y, self.clip.width, 1)
            } else {
                self.clip
            };
            self.tiles.push(TileHit {
                node_idx: focused,
                rect: hit,
            });
        }
        if let Some(inner) = inner {
            let src = {
                let node = &self.nodes[focused];
                content_box(node.x, node.y, node.w, node.h, focused == 0)
            };
            self.render_children(focused, src, inner, 0);
        }
    }

    fn render_dir(&mut self, idx: usize, rect: Rect, depth: usize) {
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
        if let Some(inner) = inner {
            let src = {
                let node = &self.nodes[idx];
                content_box(node.x, node.y, node.w, node.h, idx == 0)
            };
            self.render_children(idx, src, inner, depth + 1);
        }
    }

    fn render_file(&mut self, idx: usize, rect: Rect) {
        let (density, tint, selected) = {
            let node = &self.nodes[idx];
            let total = node.code_lines + node.comment_lines + node.blank_lines;
            let density = if total > 0 {
                ((node.code_lines * 100) / total) as u32
            } else {
                0
            };
            let tint = self
                .lang_colors
                .get(node.lang_idx as usize)
                .copied()
                .unwrap_or_else(default_tint);
            (density, tint, idx == self.selected)
        };
        draw_file_tile(self.buf, self.clip, rect, idx, density, tint, selected);
        self.tiles.push(TileHit {
            node_idx: idx,
            rect,
        });
    }

    fn render_children(&mut self, parent: usize, src: SrcBox, dest: Rect, depth: usize) {
        if depth > 64 || dest.width == 0 || dest.height == 0 {
            return;
        }
        let mut child = self.first_child.get(parent).copied().unwrap_or(usize::MAX);
        while child != usize::MAX {
            let next = self.next_sibling.get(child).copied().unwrap_or(usize::MAX);
            if self.has_match.get(child).copied().unwrap_or(false) {
                let (is_dir, cx, cy, cw, ch) = {
                    let node = &self.nodes[child];
                    (node.is_dir, node.x, node.y, node.w, node.h)
                };
                if let Some(rect) = map_child_rect(cx, cy, cw, ch, src, dest) {
                    if is_dir {
                        self.render_dir(child, rect, depth);
                    } else {
                        self.render_file(child, rect);
                    }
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
    let dims = (area.width, area.height);
    if app.layout_dims != dims {
        app.index.reset_layout_coords();
        app.index
            .compute_layout(area.width as f32 * 8.0, area.height as f32 * 16.0);
        app.layout_dims = dims;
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
        };
        renderer.render_focus(focused);
        renderer.tiles
    };
    app.tiles = tiles;
}
