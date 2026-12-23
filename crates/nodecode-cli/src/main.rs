mod app;
mod ffi;
mod ui;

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
use std::time::Duration;

fn handle_key(app: &mut App, key: KeyEvent) {
    if app.search_mode {
        match key.code {
            KeyCode::Enter => app.close_search(true),
            KeyCode::Esc => app.close_search(false),
            KeyCode::Backspace => {
                app.search_query.pop();
                app.selected = 0;
                app.rebuild_rows();
            }
            KeyCode::Char(c)
                if !key.modifiers.contains(KeyModifiers::CONTROL) && !c.is_control() =>
            {
                app.search_query.push(c);
                app.selected = 0;
                app.rebuild_rows();
            }
            _ => {}
        }
        return;
    }
    match key.code {
        KeyCode::Char('q') => app.running = false,
        KeyCode::Char('/') => app.open_search(),
        KeyCode::Char('j') | KeyCode::Down => app.move_selection(1),
        KeyCode::Char('k') | KeyCode::Up => app.move_selection(-1),
        KeyCode::Enter => app.drill_down(),
        KeyCode::Backspace => app.step_up(),
        KeyCode::Tab => app.toggle_panel(),
        KeyCode::Esc => {
            if !app.search_query.is_empty() {
                app.search_query.clear();
                app.selected = 0;
                app.rebuild_rows();
            }
        }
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
    let loop_result = run_loop(&mut terminal, &mut app);
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    loop_result
}

fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> io::Result<()> {
    while app.running {
        terminal.draw(|frame| ui::draw(frame, app))?;
        if event::poll(Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press
                    || key.kind == KeyEventKind::Repeat
                {
                    handle_key(app, key);
                }
            }
        }
    }
    Ok(())
}
