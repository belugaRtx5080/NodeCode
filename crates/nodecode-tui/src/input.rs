use crate::app::{App, Focus, ModalMode};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use nodecode_core::stats::Period;

/// Returns `true` if the application should exit.
pub fn handle_key(app: &mut App, key: KeyEvent) -> bool {
    if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
        return false;
    }

    if app.modal.is_some() {
        match key.code {
            KeyCode::Esc => app.modal = None,
            KeyCode::Enter => app.submit_modal(),
            KeyCode::Backspace => {
                app.modal_input.pop();
            }
            KeyCode::Char(c) => app.modal_input.push(c),
            _ => {}
        }
        return false;
    }

    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

    match key.code {
        KeyCode::F(1) => {
            app.show_stats = !app.show_stats;
            return false;
        }
        KeyCode::F(2) => {
            app.show_stats = false;
            app.focus = if app.focus == Focus::Editor { Focus::Tree } else { Focus::Editor };
            return false;
        }
        KeyCode::F(3) => {
            app.undo();
            return false;
        }
        KeyCode::F(4) => {
            app.open_modal(ModalMode::Find);
            return false;
        }
        KeyCode::F(5) => {
            app.show_stats = false;
            app.execute_current();
            return false;
        }
        KeyCode::F(10) => return true,
        _ => {}
    }

    if ctrl {
        match key.code {
            KeyCode::Char('q' | 'Q') => return true,
            KeyCode::Char('s' | 'S') => app.save(),
            KeyCode::Char('z' | 'Z') => app.undo(),
            KeyCode::Char('y' | 'Y') => app.redo(),
            KeyCode::Char('f' | 'F') => app.open_modal(ModalMode::Find),
            KeyCode::Char('n' | 'N') => app.open_modal(ModalMode::NewFile),
            KeyCode::Char('t' | 'T') => app.show_stats = !app.show_stats,
            KeyCode::Char('e' | 'E') => {
                app.show_stats = false;
                app.focus = if app.focus == Focus::Editor { Focus::Tree } else { Focus::Editor };
            }
            _ => {}
        }
        return false;
    }

    if app.show_stats {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q' | 't' | 'T') => app.show_stats = false,
            KeyCode::Char('1') => app.selected_period = Period::Hours24,
            KeyCode::Char('2') => app.selected_period = Period::Days7,
            KeyCode::Char('3') => app.selected_period = Period::Days30,
            KeyCode::Char('4') => app.selected_period = Period::AllTime,
            KeyCode::Left => app.selected_period = app.selected_period.prev(),
            KeyCode::Right => app.selected_period = app.selected_period.next(),
            _ => {}
        }
        return false;
    }

    if key.code == KeyCode::Esc && app.runner_output.is_some() {
        app.runner_output = None;
        return false;
    }

    match app.focus {
        Focus::Tree => handle_tree_key(app, key.code),
        Focus::Editor => handle_editor_key(app, key.code),
    }
    false
}

fn handle_tree_key(app: &mut App, code: KeyCode) {
    match code {
        KeyCode::Up => app.tree_idx = app.tree_idx.saturating_sub(1),
        KeyCode::Down => {
            if app.tree_idx + 1 < app.entries.len() {
                app.tree_idx += 1;
            }
        }
        KeyCode::Enter => {
            if let Some(entry) = app.entries.get(app.tree_idx).cloned()
                && !entry.is_dir
            {
                app.open_path(&entry.path);
            }
        }
        _ => {}
    }
}

fn handle_editor_key(app: &mut App, code: KeyCode) {
    match code {
        KeyCode::Up => {
            app.row = app.row.saturating_sub(1);
            app.clamp_col();
        }
        KeyCode::Down => {
            if app.row + 1 < app.buffer.lines.len() {
                app.row += 1;
                app.clamp_col();
            }
        }
        KeyCode::Left => {
            if app.col > 0 {
                app.col -= 1;
            } else if app.row > 0 {
                app.row -= 1;
                app.col = app.buffer.lines[app.row].len();
            }
        }
        KeyCode::Right => {
            let line_len = app.buffer.lines[app.row].len();
            if app.col < line_len {
                app.col += 1;
            } else if app.row + 1 < app.buffer.lines.len() {
                app.row += 1;
                app.col = 0;
            }
        }
        KeyCode::Enter => {
            let (r, c) = app.buffer.insert_newline(app.row, app.col);
            app.row = r;
            app.col = c;
        }
        KeyCode::Backspace => {
            let (r, c) = app.buffer.backspace(app.row, app.col);
            app.row = r;
            app.col = c;
        }
        KeyCode::Tab => {
            for _ in 0..4 {
                app.col = app.buffer.insert_char(app.row, app.col, ' ');
            }
        }
        KeyCode::Char(c) => {
            app.col = app.buffer.insert_char(app.row, app.col, c);
        }
        _ => {}
    }
}
