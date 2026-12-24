use crate::ffi::{FileNode, ProjectIndex};
use std::collections::HashMap;

pub struct SelectionSummary {
    pub name: String,
    pub path: String,
    pub files: u64,
    pub lines: u64,
    pub code: u64,
    pub comments: u64,
    pub blanks: u64,
    pub unclassified: u64,
    pub bytes: u64,
    pub share_pct: f64,
}

fn is_descendant(nodes: &[FileNode], mut idx: usize, ancestor: usize) -> bool {
    let mut guard = 0usize;
    loop {
        if idx == ancestor {
            return true;
        }
        if idx >= nodes.len() {
            return false;
        }
        let parent = nodes[idx].parent_idx;
        if parent == u32::MAX {
            return false;
        }
        idx = parent as usize;
        guard += 1;
        if guard > nodes.len() {
            return false;
        }
    }
}

fn node_title(idx: usize, node: &FileNode) -> String {
    if idx == 0 {
        let raw = node.path_str();
        let trimmed = raw.trim_end_matches('/');
        let base = trimmed.rsplit('/').next().unwrap_or("");
        if base.is_empty() || base == "." || base == ".." {
            return "root".to_string();
        }
        return base.to_string();
    }
    let name = node.name_str();
    if name.is_empty() {
        "unnamed".to_string()
    } else {
        name
    }
}

pub fn selection_summary(index: &ProjectIndex, selected_idx: usize) -> Option<SelectionSummary> {
    let nodes = index.nodes_slice();
    if nodes.is_empty() {
        return None;
    }
    let safe_idx = selected_idx.min(nodes.len() - 1);
    let node = &nodes[safe_idx];
    let mut files = 0u64;
    let mut scanned_lines = 0u64;
    if node.is_dir {
        for (i, candidate) in nodes.iter().enumerate() {
            if candidate.is_dir || !is_descendant(nodes, i, safe_idx) {
                continue;
            }
            files += 1;
            let classified =
                candidate.code_lines + candidate.comment_lines + candidate.blank_lines;
            scanned_lines += (candidate.total_lines as u64).max(classified);
        }
    } else {
        files = 1;
        let classified = node.code_lines + node.comment_lines + node.blank_lines;
        scanned_lines = (node.total_lines as u64).max(classified);
    }
    let classified = node.code_lines + node.comment_lines + node.blank_lines;
    let lines = if node.is_dir {
        scanned_lines.max(classified)
    } else {
        scanned_lines
    };
    let unclassified = lines.saturating_sub(classified);
    let project_lines =
        index.total_code_lines + index.total_comment_lines + index.total_blank_lines;
    let share_pct = if project_lines > 0 {
        (lines as f64 / project_lines as f64) * 100.0
    } else {
        0.0
    };
    Some(SelectionSummary {
        name: node_title(safe_idx, node),
        path: node.path_str(),
        files,
        lines,
        code: node.code_lines,
        comments: node.comment_lines,
        blanks: node.blank_lines,
        unclassified,
        bytes: node.bytes,
        share_pct,
    })
}

pub fn language_order(index: &ProjectIndex) -> Vec<(usize, u64)> {
    let mut order: Vec<(usize, u64)> = (0..index.lang_count.min(index.langs.len()))
        .map(|i| (i, index.langs[i].code_lines))
        .collect();
    order.sort_by(|a, b| b.1.cmp(&a.1));
    order
}

pub fn source_cache_bytes(cache: &HashMap<String, Vec<String>>) -> usize {
    let mut total = cache.capacity()
        * (std::mem::size_of::<String>() + std::mem::size_of::<Vec<String>>() + 9);
    for (path, lines) in cache {
        total += path.capacity();
        total += lines.capacity() * std::mem::size_of::<String>();
        for line in lines {
            total += line.capacity();
        }
    }
    total
}

pub fn cached_tile_count(index: &ProjectIndex) -> u64 {
    index
        .nodes_slice()
        .iter()
        .filter(|node| !node.is_dir && node.w > 0.0 && node.h > 0.0)
        .count() as u64
}
