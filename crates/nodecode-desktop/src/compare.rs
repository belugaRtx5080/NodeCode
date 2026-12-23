use crate::canvas::ViewportState;
use crate::ffi::{fmt_mb_spaced, fmt_u64_spaced, now_ms, ProjectIndex};
use crate::theme::{subtle_button, TEXT_ACTIVE, TEXT_DIM, TEXT_MUTED};
use egui::{RichText, ScrollArea, Ui, Vec2};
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

pub struct CompareMetrics {
    pub code: u64,
    pub comments: u64,
    pub blanks: u64,
    pub bytes: u64,
    pub files: u64,
    pub share: String,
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

fn language_share(idx: &ProjectIndex) -> String {
    let mut entries: Vec<(String, u64)> = Vec::new();
    for i in 0..idx.lang_count {
        let lang = &idx.langs[i];
        entries.push((lang.name_str(), lang.code_lines));
    }
    let total: u64 = entries.iter().map(|e| e.1).sum();
    let use_bytes = total == 0;
    if use_bytes {
        for (i, entry) in entries.iter_mut().enumerate() {
            entry.1 = idx.langs[i].bytes;
        }
    }
    let denom: u64 = entries.iter().map(|e| e.1).sum::<u64>().max(1);
    entries.sort_by(|a, b| b.1.cmp(&a.1));
    entries.truncate(2);
    if entries.is_empty() {
        return "0.0%".to_string();
    }
    entries
        .iter()
        .map(|(name, val)| format!("{} {:.1}%", name, *val as f64 * 100.0 / denom as f64))
        .collect::<Vec<_>>()
        .join("  |  ")
}

fn snapshot(project: &CompareProject) -> Option<CompareMetrics> {
    let guard = project.index.try_lock().ok()?;
    if guard.is_scanning_now() {
        return None;
    }
    Some(CompareMetrics {
        code: guard.total_code_lines,
        comments: guard.total_comment_lines,
        blanks: guard.total_blank_lines,
        bytes: guard.total_bytes,
        files: guard.total_files,
        share: language_share(&guard),
    })
}

fn fmt_delta(value: i128) -> String {
    if value >= 0 {
        format!("+{}", fmt_u64_spaced(value as u64))
    } else {
        format!("-{}", fmt_u64_spaced((-value) as u64))
    }
}

fn fmt_delta_mb(delta_bytes: i128) -> String {
    let mb = delta_bytes as f64 / (1024.0 * 1024.0);
    let sign = if mb >= 0.0 { "+" } else { "-" };
    let abs = mb.abs();
    let whole = abs.trunc() as u64;
    let mut frac = ((abs - whole as f64) * 100.0).round() as u64;
    let mut whole_out = whole;
    if frac >= 100 {
        whole_out += 1;
        frac = 0;
    }
    format!("{}{}.{:02} MB", sign, fmt_u64_spaced(whole_out), frac)
}

fn metric_row(ui: &mut Ui, label: &str, value: String) {
    ui.label(RichText::new(label).monospace().size(10.5).color(TEXT_MUTED));
    ui.label(
        RichText::new(value)
            .monospace()
            .strong()
            .size(18.0)
            .color(TEXT_ACTIVE),
    );
}

fn delta_row(ui: &mut Ui, label: &str, value: String) {
    ui.label(
        RichText::new(format!("  {}  {}", label, value))
            .monospace()
            .size(11.5)
            .color(TEXT_DIM),
    );
}

pub fn draw_compare_sidebar(ui: &mut Ui, state: &mut CompareState, current_path: &str) {
    ui.label(
        RichText::new("COMPARE PROJECTS")
            .monospace()
            .strong()
            .color(TEXT_ACTIVE),
    );
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let input_w = (ui.available_width() - 82.0).max(72.0);
        ui.add(
            egui::TextEdit::singleline(&mut state.add_input)
                .desired_width(input_w)
                .font(egui::TextStyle::Monospace),
        );
        if subtle_button(ui, "[ Add ]", false).clicked() {
            let path = state.add_input.trim().to_string();
            if state.add_project(&path) {
                state.add_input.clear();
            }
        }
    });
    if subtle_button(ui, &format!("[ Use Current ] {}", current_path), false).clicked() {
        state.add_input = current_path.to_string();
    }
    ui.add_space(6.0);
    ui.separator();
    let metrics: Vec<Option<CompareMetrics>> =
        state.projects.iter().map(snapshot).collect();
    let base = metrics.iter().flatten().next().map(|m| {
        (
            m.code,
            m.comments,
            m.blanks,
            m.bytes,
            m.files,
        )
    });
    let mut remove_idx: Option<usize> = None;
    ScrollArea::vertical()
        .id_salt("compare_sidebar_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (i, project) in state.projects.iter().enumerate() {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{}. {}", i + 1, project.name))
                            .monospace()
                            .strong()
                            .size(13.0)
                            .color(TEXT_ACTIVE),
                    );
                    if state.projects.len() > 1 && subtle_button(ui, "[ X ]", false).clicked() {
                        remove_idx = Some(i);
                    }
                });
                ui.label(
                    RichText::new(&project.path)
                        .monospace()
                        .size(9.5)
                        .color(TEXT_DIM),
                );
                ui.add_space(2.0);
                if let Some(m) = &metrics[i] {
                    metric_row(ui, "Pure Code", fmt_u64_spaced(m.code));
                    metric_row(ui, "Comments", fmt_u64_spaced(m.comments));
                    metric_row(ui, "Blanks", fmt_u64_spaced(m.blanks));
                    metric_row(ui, "Total Size MB", fmt_mb_spaced(m.bytes));
                    metric_row(ui, "Files", fmt_u64_spaced(m.files));
                    ui.label(
                        RichText::new(format!("Language Share  {}", m.share))
                            .monospace()
                            .size(11.5)
                            .color(TEXT_ACTIVE),
                    );
                    if let Some(b) = base {
                        if i > 0 {
                            ui.add_space(2.0);
                            delta_row(ui, "Pure Code", fmt_delta(m.code as i128 - b.0 as i128));
                            delta_row(ui, "Comments", fmt_delta(m.comments as i128 - b.1 as i128));
                            delta_row(ui, "Blanks", fmt_delta(m.blanks as i128 - b.2 as i128));
                            delta_row(ui, "Size", fmt_delta_mb(m.bytes as i128 - b.3 as i128));
                            delta_row(ui, "Files", fmt_delta(m.files as i128 - b.4 as i128));
                        } else {
                            delta_row(ui, "Delta", "baseline".to_string());
                        }
                    }
                } else {
                    let elapsed = unsafe { now_ms() } - project.scan_started_ms;
                    ui.label(
                        RichText::new(format!("Indexing... {:.0} ms", elapsed))
                            .monospace()
                            .size(14.0)
                            .color(TEXT_MUTED),
                    );
                    ui.ctx().request_repaint();
                }
                ui.separator();
            }
        });
    if let Some(idx) = remove_idx {
        state.projects.remove(idx);
    }
    if state.projects.len() < 2 {
        ui.add_space(6.0);
        ui.label(
            RichText::new("Add at least two project paths for side-by-side comparison.")
                .monospace()
                .size(11.0)
                .color(TEXT_MUTED),
        );
    }
}
