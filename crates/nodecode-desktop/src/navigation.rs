use crate::canvas::ViewportState;
use crate::ffi::FileNode;
use egui::Vec2;

pub fn in_focus_subtree(nodes: &[FileNode], idx: usize, focused_idx: usize) -> bool {
    if focused_idx == 0 || focused_idx >= nodes.len() || idx == focused_idx {
        return true;
    }
    let mut cur = idx;
    while cur < nodes.len() && cur != 0 {
        let parent = nodes[cur].parent_idx;
        if parent == u32::MAX {
            return false;
        }
        let p = parent as usize;
        if p == focused_idx {
            return true;
        }
        if p >= nodes.len() || p == cur {
            return false;
        }
        cur = p;
    }
    false
}

pub fn breadcrumb_chain(nodes: &[FileNode], focused_idx: usize) -> Vec<usize> {
    let mut chain = Vec::new();
    if nodes.is_empty() {
        return chain;
    }
    let mut cur = focused_idx.min(nodes.len() - 1);
    let mut guard = 0usize;
    loop {
        chain.push(cur);
        if cur == 0 {
            break;
        }
        let parent = nodes[cur].parent_idx;
        if parent == u32::MAX {
            break;
        }
        let p = parent as usize;
        if p >= nodes.len() || p == cur {
            break;
        }
        cur = p;
        guard += 1;
        if guard > nodes.len() {
            break;
        }
    }
    chain.reverse();
    chain
}

pub fn focus_dir(
    state: &mut ViewportState,
    nodes: &[FileNode],
    dir_idx: usize,
    viewport_size: Vec2,
) {
    if dir_idx >= nodes.len() || !nodes[dir_idx].is_dir {
        return;
    }
    state.focused_dir_idx = dir_idx;
    if dir_idx == 0 {
        state.selected_node = None;
    } else {
        state.selected_node = Some(dir_idx);
        state.scroll_tree_to_selected = true;
    }
    let node = nodes[dir_idx];
    let vs = if viewport_size.x > 16.0 && viewport_size.y > 16.0 {
        viewport_size
    } else {
        state.last_layout_size
    };
    if vs.x > 16.0 && vs.y > 16.0 {
        state.focus_node(&node, vs);
    }
}

pub fn step_up_dir(state: &mut ViewportState, nodes: &[FileNode], viewport_size: Vec2) {
    if nodes.is_empty() || state.focused_dir_idx == 0 || state.focused_dir_idx >= nodes.len() {
        return;
    }
    let cur = state.focused_dir_idx;
    let parent = nodes[cur].parent_idx;
    let target = if parent == u32::MAX {
        0
    } else {
        (parent as usize).min(nodes.len() - 1)
    };
    focus_dir(state, nodes, target, viewport_size);
}
