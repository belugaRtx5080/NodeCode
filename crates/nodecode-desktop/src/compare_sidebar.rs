use crate::compare::{CompareProject, CompareState};
use crate::ffi::{fmt_mb_spaced, fmt_u64_spaced, now_ms, ProjectIndex};
use crate::theme::{subtle_button, TEXT_ACTIVE, TEXT_DIM, TEXT_MUTED};
use egui::{Align, Key, Layout, RichText, ScrollArea, Ui};

struct CompareMetrics {
    code: u64,
    comments: u64,
    blanks: u64,
    bytes: u64,
    files: u64,
    share: String,
}

#[derive(Clone, Copy)]
struct Baseline {
    code: u64,
    comments: u64,
    blanks: u64,
    bytes: u64,
    files: u64,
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

fn baseline_metric_row(ui: &mut Ui, label: &str, value: String) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).monospace().size(10.5).color(TEXT_MUTED));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(value)
                    .monospace()
                    .strong()
                    .size(16.0)
                    .color(TEXT_ACTIVE),
            );
        });
    });
    ui.add_space(1.0);
}

fn delta_hero(ui: &mut Ui, label: &str, value: String) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).monospace().size(10.5).color(TEXT_MUTED));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(value)
                    .monospace()
                    .strong()
                    .size(23.0)
                    .color(TEXT_ACTIVE),
            );
        });
    });
    ui.add_space(1.0);
}

fn draw_metrics(ui: &mut Ui, i: usize, m: &CompareMetrics, baseline: Option<Baseline>) {
    if i == 0 {
        baseline_metric_row(ui, "Pure Code", fmt_u64_spaced(m.code));
        baseline_metric_row(ui, "Comments", fmt_u64_spaced(m.comments));
        baseline_metric_row(ui, "Blanks", fmt_u64_spaced(m.blanks));
        baseline_metric_row(ui, "Text Size", fmt_mb_spaced(m.bytes));
        baseline_metric_row(ui, "Files", fmt_u64_spaced(m.files));
    } else if let Some(b) = baseline {
        ui.label(
            RichText::new("DELTA VS BASELINE")
                .monospace()
                .size(9.5)
                .color(TEXT_DIM),
        );
        ui.add_space(2.0);
        delta_hero(ui, "Pure Code", fmt_delta(m.code as i128 - b.code as i128));
        delta_hero(ui, "Comments", fmt_delta(m.comments as i128 - b.comments as i128));
        delta_hero(ui, "Blanks", fmt_delta(m.blanks as i128 - b.blanks as i128));
        delta_hero(ui, "Text Size", fmt_delta_mb(m.bytes as i128 - b.bytes as i128));
        delta_hero(ui, "Files", fmt_delta(m.files as i128 - b.files as i128));
        ui.add_space(3.0);
        ui.label(
            RichText::new(format!(
                "{} code  |  {}  |  {} files",
                fmt_u64_spaced(m.code),
                fmt_mb_spaced(m.bytes),
                fmt_u64_spaced(m.files)
            ))
            .monospace()
            .size(10.0)
            .color(TEXT_MUTED),
        );
    }
    ui.add_space(2.0);
    ui.label(
        RichText::new(format!("Language Share  {}", m.share))
            .monospace()
            .size(10.5)
            .color(TEXT_ACTIVE),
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
    let mut submit = false;
    ui.horizontal(|ui| {
        let input_w = (ui.available_width() - 76.0).max(72.0);
        let response = ui.add(
            egui::TextEdit::singleline(&mut state.add_input)
                .hint_text("Project directory...")
                .desired_width(input_w)
                .font(egui::TextStyle::Monospace),
        );
        if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            submit = true;
        }
        if subtle_button(ui, "[ Add ]", false).clicked() {
            submit = true;
        }
    });
    if submit {
        let path = state.add_input.trim().to_string();
        if state.add_project(&path) {
            state.add_input.clear();
        }
    }
    ui.horizontal(|ui| {
        if subtle_button(ui, "[ Use Current Path ]", false).clicked() {
            state.add_input = current_path.to_string();
        }
        ui.label(
            RichText::new(format!("{} loaded", fmt_u64_spaced(state.projects.len() as u64)))
                .monospace()
                .size(9.5)
                .color(TEXT_DIM),
        );
    });
    ui.add_space(6.0);
    ui.separator();
    let metrics: Vec<Option<CompareMetrics>> = state.projects.iter().map(snapshot).collect();
    let baseline = metrics.iter().flatten().next().map(|m| Baseline {
        code: m.code,
        comments: m.comments,
        blanks: m.blanks,
        bytes: m.bytes,
        files: m.files,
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
                            .size(14.0)
                            .color(TEXT_ACTIVE),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if state.projects.len() > 1 && subtle_button(ui, "[ X ]", false).clicked() {
                            remove_idx = Some(i);
                        }
                    });
                });
                ui.label(
                    RichText::new(&project.path)
                        .monospace()
                        .size(9.5)
                        .color(TEXT_DIM),
                );
                ui.add_space(3.0);
                if let Some(m) = &metrics[i] {
                    draw_metrics(ui, i, m, baseline);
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
                ui.add_space(4.0);
                ui.separator();
            }
        });
    if let Some(idx) = remove_idx {
        state.projects.remove(idx);
    }
    if state.projects.len() < 2 {
        ui.add_space(6.0);
        ui.label(
            RichText::new("Add another directory path to compare projects side by side.")
                .monospace()
                .size(10.5)
                .color(TEXT_MUTED),
        );
    }
}
