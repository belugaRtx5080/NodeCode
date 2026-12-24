mod app;
mod ffi;
mod navigation;
mod theme;
mod tile_render;
mod treemap_tui;
mod ui;
mod ui_panels;

use app::App;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ffi::{now_ms, ProjectIndex};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;

fn handle_key(app: &mut App, key: KeyEvent) {
    if app.search_mode {
        match key.code {
            KeyCode::Enter => app.close_search(true),
            KeyCode::Esc => app.close_search(false),
            KeyCode::Backspace => {
                app.search_query.pop();
                app.rebuild_rows();
            }
            KeyCode::Char(c)
                if !key.modifiers.contains(KeyModifiers::CONTROL) && !c.is_control() =>
            {
                app.search_query.push(c);
                app.rebuild_rows();
            }
            _ => {}
        }
        return;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL)
        && matches!(key.code, KeyCode::Char('c' | 'C'))
    {
        app.running = false;
        return;
    }
    match key.code {
        KeyCode::Char('q') => app.running = false,
        KeyCode::Char('/') => app.open_search(),
        KeyCode::Char('h') | KeyCode::Left => app.move_tile(-1, 0),
        KeyCode::Char('l') | KeyCode::Right => app.move_tile(1, 0),
        KeyCode::Char('k') | KeyCode::Up => app.move_tile(0, -1),
        KeyCode::Char('j') | KeyCode::Down => app.move_tile(0, 1),
        KeyCode::Enter => app.drill_down(),
        KeyCode::Backspace => app.step_up(),
        KeyCode::Tab => app.toggle_full_map(),
        KeyCode::PageUp => app.scroll_metrics(-5),
        KeyCode::PageDown => app.scroll_metrics(5),
        KeyCode::Esc => app.clear_filter(),
        _ => {}
    }
}

fn main() -> io::Result<()> {
    let start_ms = unsafe { now_ms() };
    let path = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    enable_raw_mode()?;
    let mut out = io::stdout();
    execute!(out, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(out);
    let mut terminal = Terminal::new(backend)?;
    let init_ms = unsafe { now_ms() } - start_ms;
    let mut index = ProjectIndex::new_boxed();
    index.scan(&path);
    index.telemetry.init_ms = init_ms;
    index.telemetry.total_ms += init_ms;
    index.compute_layout(1280.0, 800.0);
    let mut app = App::new(index);
    terminal.draw(|frame| ui::draw(frame, &mut app))?;
    while app.running {
        match event::read()? {
            Event::Key(key)
                if key.kind == KeyEventKind::Press || key.kind == KeyEventKind::Repeat =>
            {
                handle_key(&mut app, key);
                if app.running {
                    terminal.draw(|frame| ui::draw(frame, &mut app))?;
                }
            }
            Event::Resize(_, _) => {
                terminal.draw(|frame| ui::draw(frame, &mut app))?;
            }
            _ => {}
        }
    }
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}
