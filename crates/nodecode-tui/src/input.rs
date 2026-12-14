use crate::app::{App, Focus};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// Returns `true` if the application should exit.
pub fn handle_key(app: &mut App, key: KeyEvent) -> bool {
    if key.kind != KeyEventKind::Press {
        return false;
    }

    if key.modifiers.contains(KeyModifiers::CONTROL) {
        match key.code {
            KeyCode::Char('q') => return true,
            KeyCode::Char('s') => app.save(),
            KeyCode::Char('e') => {
                app.focus = if app.focus == Focus::Editor {
                    Focus::Tree
                } else {
                    Focus::Editor
                };
            }
            _ => {}
        }
        return false;
    }

    if key.code == KeyCode::F(5) {
        app.execute_current();
        return false;
    }
    if key.code == KeyCode::Esc {
        if app.show_stats {
            app.show_stats = false;
            return false;
        }
        if app.runner_output.is_some() {
            app.runner_output = None;
            return false;
        }
    }
    if app.show_stats {
        return false;
    }
    if false {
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
            app.buffer.insert_newline(app.row, app.col);
            app.row += 1;
            app.col = 0;
        }
        KeyCode::Backspace => {
            let (r, c) = app.buffer.backspace(app.row, app.col);
            app.row = r;
            app.col = c;
        }
        KeyCode::Tab => {
            for _ in 0..4 {
                app.buffer.insert_char(app.row, app.col, ' ');
                app.col += 1;
            }
        }
        KeyCode::Char(c) => {
            app.buffer.insert_char(app.row, app.col, c);
            app.col += 1;
        }
        _ => {}
    }
}
