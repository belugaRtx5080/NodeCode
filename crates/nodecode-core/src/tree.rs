use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct TreeEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub depth: usize,
}

const IGNORED_DIRS: &[&str] = &["target", ".git", ".zed", ".vscode", "node_modules", "__pycache__"];

pub fn scan_workspace(root: impl AsRef<Path>, max_depth: usize) -> Vec<TreeEntry> {
    let mut entries = Vec::new();
    walk_dir(root.as_ref(), 0, max_depth, &mut entries);
    entries
}

fn walk_dir(dir: &Path, depth: usize, max_depth: usize, out: &mut Vec<TreeEntry>) {
    if depth > max_depth {
        return;
    }
    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };

    let mut items: Vec<_> = read_dir.filter_map(Result::ok).collect();
    items.sort_by(|a, b| {
        let a_dir = a.file_type().map(|t| t.is_dir()).unwrap_or(false);
        let b_dir = b.file_type().map(|t| t.is_dir()).unwrap_or(false);
        b_dir.cmp(&a_dir).then_with(|| a.file_name().cmp(&b.file_name()))
    });

    for item in items {
        let name = item.file_name().to_string_lossy().to_string();
        if name.starts_with('.') && name != ".gitignore" {
            continue;
        }
        let path = item.path();
        let is_dir = item.file_type().map(|t| t.is_dir()).unwrap_or(false);

        if is_dir && IGNORED_DIRS.contains(&name.as_str()) {
            continue;
        }

        out.push(TreeEntry {
            name,
            path: path.clone(),
            is_dir,
            depth,
        });

        if is_dir {
            walk_dir(&path, depth + 1, max_depth, out);
        }
    }
}
