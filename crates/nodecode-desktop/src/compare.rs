use crate::canvas::ViewportState;
use crate::ffi::{now_ms, ProjectIndex};
use egui::Vec2;
use std::sync::{Arc, Mutex};

pub struct CompareProject {
    pub path: String,
    pub name: String,
    pub index: Arc<Mutex<Box<ProjectIndex>>>,
    pub viewport: ViewportState,
    pub layout_size: Vec2,
    pub weight: u64,
    pub scan_started_ms: f64,
}

#[derive(Default)]
pub struct CompareState {
    pub active: bool,
    pub add_input: String,
    pub projects: Vec<CompareProject>,
    pub master: ViewportState,
}

impl CompareState {
    pub fn toggle(&mut self, current_path: &str) {
        self.active = !self.active;
        if self.active {
            if self.projects.is_empty() {
                self.add_project(current_path);
            }
            if self.add_input.trim().is_empty() {
                self.add_input = current_path.to_string();
            }
        }
    }

    pub fn set_3d(&mut self, enabled: bool) {
        self.master.is_3d = enabled;
    }

    pub fn reset(&mut self) {
        self.master.reset_view();
    }

    pub fn add_project(&mut self, path: &str) -> bool {
        let trimmed = path.trim().to_string();
        if trimmed.is_empty() {
            return false;
        }
        if !std::path::Path::new(&trimmed).exists() {
            return false;
        }
        if self.projects.iter().any(|p| p.path == trimmed) {
            return true;
        }
        let index = Arc::new(Mutex::new(ProjectIndex::new_boxed()));
        let scan_path = trimmed.clone();
        let idx_clone = Arc::clone(&index);
        std::thread::spawn(move || {
            if let Ok(mut guard) = idx_clone.lock() {
                guard.scan(&scan_path);
                guard.compute_layout(1280.0, 800.0);
            }
        });
        let name = std::path::Path::new(&trimmed)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| trimmed.clone());
        self.projects.push(CompareProject {
            path: trimmed,
            name,
            index,
            viewport: ViewportState::default(),
            layout_size: Vec2::ZERO,
            weight: 1,
            scan_started_ms: unsafe { now_ms() },
        });
        true
    }
}
