use crate::app::{App, Focus};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use nodecode_core::stats::Period;

/// Returns `true` if the application should exit.
pub fn handle_key(app: &mut App, key: KeyEvent) -> bool {
    if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
        return false;
    }

    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

    // Global function keys (work in any keyboard layout)
    match key.code {
        KeyCode::F(1) => {
            app.show_stats = !app.show_stats;
            return false;
        }
        KeyCode::F(2) => {
            app.show_stats = false;
            app.focus = if app.focus == Focus::Editor {
                Focus::Tree
            } else {
                Focus::Editor
            };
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

    // Global Ctrl shortcuts (supports Latin & Russian key positions)
    if ctrl {
        match key.code {
            KeyCode::Char('q' | 'Q' | 'й' | 'Й') => return true,
            KeyCode::Char('s' | 'S' | 'ы' | 'Ы') => {
                app.save();
                return false;
            }
            KeyCode::Char('t' | 'T' | 'е' | 'Е') => {
                app.show_stats = !app.show_stats;
                return false;
            }
            KeyCode::Char('e' | 'E' | 'у' | 'У') => {
                app.show_stats = false;
                app.focus = if app.focus == Focus::Editor {
                    Focus::Tree
                } else {
                    Focus::Editor
                };
                return false;
            }
            other => {
                app.status_msg = format!("Unbound Ctrl+{other:?} (Use Ctrl+T, Ctrl+S, Ctrl+E, Ctrl+Q)");
                return false;
            }
        }
    }

    // Stats Dashboard controls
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
