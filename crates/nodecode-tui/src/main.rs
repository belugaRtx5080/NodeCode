mod app;
mod input;
mod modal;
mod mouse;
mod stats_ui;
mod ui;

use app::App;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{env, io};

fn main() -> io::Result<()> {
    let file_arg = env::args().nth(1);
    let mut app = App::new(file_arg)?;

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let res = run_loop(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    res
}

fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| {
            if app.show_stats {
                stats_ui::draw_stats_screen(f, app);
            } else {
                ui::draw(f, app);
            }
            modal::draw_modal(f, app);
        })?;
        match event::read()? {
            Event::Key(key) if input::handle_key(app, key) => break,
            Event::Mouse(mouse) if mouse::handle_mouse(app, mouse) => break,
            _ => {}
        }
    }
    Ok(())
}
