use crate::app::{App, Focus, ModalMode};
use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use nodecode_core::stats::Period;
use ratatui::layout::{Position, Rect};

fn contains(rect: Rect, x: u16, y: u16) -> bool {
    rect.width > 0 && rect.height > 0 && rect.contains(Position { x, y })
}

/// Returns `true` if the user clicked `[ QUIT ]`.
pub fn handle_mouse(app: &mut App, mouse: MouseEvent) -> bool {
    let x = mouse.column;
    let y = mouse.row;

    match mouse.kind {
        MouseEventKind::Down(MouseButton::Left) => {
            if contains(app.hitboxes.btn_quit, x, y) {
                return true;
            }
            if contains(app.hitboxes.btn_new, x, y) {
                app.open_modal(ModalMode::NewFile);
                return false;
            }
            if contains(app.hitboxes.btn_find, x, y) {
                app.open_modal(ModalMode::Find);
                return false;
            }
            if contains(app.hitboxes.btn_stats, x, y) {
                app.show_stats = !app.show_stats;
                return false;
            }
            if contains(app.hitboxes.btn_files, x, y) {
                app.show_stats = false;
                app.focus = if app.focus == Focus::Editor { Focus::Tree } else { Focus::Editor };
                return false;
            }
            if contains(app.hitboxes.btn_run, x, y) {
                app.show_stats = false;
                app.execute_current();
                return false;
            }
            if contains(app.hitboxes.btn_undo, x, y) {
                app.undo();
                return false;
            }
            if contains(app.hitboxes.btn_save, x, y) {
                app.save();
                return false;
            }

            if app.show_stats {
                let periods = [Period::Hours24, Period::Days7, Period::Days30, Period::AllTime];
                for (i, rect) in app.hitboxes.period_cards.iter().enumerate() {
                    if contains(*rect, x, y) {
                        app.selected_period = periods[i];
                        return false;
                    }
                }
                return false;
            }

            if contains(app.hitboxes.tree_area, x, y) {
                app.focus = Focus::Tree;
                let clicked_row = y.saturating_sub(app.hitboxes.tree_area.y + 1) as usize;
                if let Some(entry) = app.entries.get(clicked_row).cloned() {
                    app.tree_idx = clicked_row;
                    if !entry.is_dir {
                        app.open_path(&entry.path);
                    }
                }
                return false;
            }

            if contains(app.hitboxes.editor_area, x, y) {
                app.focus = Focus::Editor;
                let rel_y = y.saturating_sub(app.hitboxes.editor_area.y + 1) as usize;
                let target_row = app.scroll_y + rel_y;
                if target_row < app.buffer.lines.len() {
                    app.row = target_row;
                    let text_start_x = app.hitboxes.editor_area.x + 1 + 7;
                    app.col = x.saturating_sub(text_start_x) as usize;
                    app.clamp_col();
                }
            }
        }
        MouseEventKind::ScrollUp => {
            if app.focus == Focus::Tree {
                app.tree_idx = app.tree_idx.saturating_sub(1);
            } else {
                app.row = app.row.saturating_sub(3);
                app.clamp_col();
            }
        }
        MouseEventKind::ScrollDown => {
            if app.focus == Focus::Tree {
                if app.tree_idx + 1 < app.entries.len() {
                    app.tree_idx += 1;
                }
            } else if !app.buffer.lines.is_empty() {
                app.row = (app.row + 3).min(app.buffer.lines.len() - 1);
                app.clamp_col();
            }
        }
        _ => {}
    }
    false
}
