use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use nodecode_core::buffer::TextBuffer;
use nodecode_core::format::{format_bytes, format_commas};
use nodecode_core::stats::{Period, StatsStore};
use nodecode_core::syntax::{highlight_line, LineState, TokenKind};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Terminal,
};
use std::{env, io, path::Path};

struct App {
    buffer: TextBuffer,
    store: StatsStore,
    ext: String,
    row: usize,
    col: usize,
    scroll_y: usize,
    status_msg: String,
}

impl App {
    fn new(path: Option<String>) -> io::Result<Self> {
        let store = StatsStore::default_store()?;
        let (buffer, ext, status_msg) = match path {
            Some(p) => {
                let ext = Path::new(&p)
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("rs")
                    .to_string();
                let buf = TextBuffer::from_file(&p).unwrap_or_else(|_| {
                    let mut b = TextBuffer::empty();
                    b.path = Some(p.into());
                    b
                });
                (buf, ext, "Ctrl+S: Save & Log Stats | Ctrl+Q: Quit".into())
            }
            None => {
                let mut b = TextBuffer::empty();
                b.path = Some("scratch.rs".into());
                (
                    b,
                    "rs".into(),
                    "Editing scratch.rs | Ctrl+S: Save & Log Stats | Ctrl+Q: Quit".into(),
                )
            }
        };

        Ok(Self {
            buffer,
            store,
            ext,
            row: 0,
            col: 0,
            scroll_y: 0,
            status_msg,
        })
    }

    fn clamp_col(&mut self) {
        let max_col = self.buffer.lines.get(self.row).map(|l| l.len()).unwrap_or(0);
        if self.col > max_col {
            self.col = max_col;
        }
    }

    fn save(&mut self) {
        match self.buffer.save() {
            Ok((added_lines, added_bytes)) => {
                let _ = self.store.record(added_lines, added_bytes);
                self.status_msg = format!(
                    "Saved! +{} lines (+{}) logged to stats",
                    format_commas(added_lines),
                    format_bytes(added_bytes)
                );
            }
            Err(e) => self.status_msg = format!("Save error: {e}"),
        }
    }
}

fn token_color(kind: TokenKind) -> Color {
    match kind {
        TokenKind::Keyword => Color::Rgb(96, 165, 250),
        TokenKind::Type => Color::Rgb(52, 211, 153),
        TokenKind::StringLit => Color::Rgb(251, 191, 36),
        TokenKind::Number => Color::Rgb(244, 114, 182),
        TokenKind::Comment => Color::Rgb(107, 114, 128),
        TokenKind::Function => Color::Rgb(167, 139, 250),
        TokenKind::Operator => Color::Rgb(148, 163, 184),
        TokenKind::Plain => Color::Rgb(226, 232, 240),
    }
}

fn main() -> io::Result<()> {
    let file_arg = env::args().nth(1);
    let mut app = App::new(file_arg)?;

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let res = run_loop(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    res
}

fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),
                    Constraint::Min(5),
                    Constraint::Length(3),
                ])
                .split(f.area());

            let file_label = app
                .buffer
                .path
                .as_ref()
                .and_then(|p| p.to_str())
                .unwrap_or("[untitled]");

            let header_text = format!(
                " NODECODE │ {} │ Lines: {} │ Size: {} ",
                file_label,
                format_commas(app.buffer.total_lines()),
                format_bytes(app.buffer.total_bytes())
            );
            let header = Paragraph::new(header_text)
                .style(Style::default().fg(Color::Rgb(147, 197, 253)).bg(Color::Rgb(10, 14, 23)))
                .block(Block::default().borders(Borders::ALL).title(" WORKSPACE "));
            f.render_widget(header, chunks[0]);

            let viewport_height = chunks[1].height.saturating_sub(2) as usize;
            if app.row < app.scroll_y {
                app.scroll_y = app.row;
            } else if app.row >= app.scroll_y + viewport_height && viewport_height > 0 {
                app.scroll_y = app.row + 1 - viewport_height;
            }

            let mut state = LineState::Normal;
            let mut rendered_lines = Vec::new();
            for (idx, line) in app.buffer.lines.iter().enumerate() {
                let (spans, next_state) = highlight_line(line, state, &app.ext);
                state = next_state;
                if idx < app.scroll_y || idx >= app.scroll_y + viewport_height {
                    continue;
                }
                let mut row_spans = vec![Span::styled(
                    format!("{:>4} │ ", idx + 1),
                    Style::default().fg(Color::Rgb(75, 85, 99)),
                )];
                for s in spans {
                    row_spans.push(Span::styled(
                        line[s.start..s.end].to_string(),
                        Style::default().fg(token_color(s.kind)),
                    ));
                }
                rendered_lines.push(Line::from(row_spans));
            }

            let editor = Paragraph::new(rendered_lines)
                .style(Style::default().bg(Color::Rgb(5, 5, 8)))
                .block(Block::default().borders(Borders::ALL).title(" EDITOR "));
            f.render_widget(editor, chunks[1]);

            let s24 = app.store.query(Period::Hours24).unwrap_or_default();
            let sall = app.store.query(Period::AllTime).unwrap_or_default();
            let footer_text = format!(
                " {} │ 24h: {} lines ({}) │ All-Time: {} lines ({}) ",
                app.status_msg,
                format_commas(s24.lines),
                format_bytes(s24.bytes),
                format_commas(sall.lines),
                format_bytes(sall.bytes),
            );
            let footer = Paragraph::new(footer_text)
                .style(Style::default().fg(Color::Rgb(52, 211, 153)).bg(Color::Rgb(10, 14, 23)))
                .block(Block::default().borders(Borders::ALL).title(" STATS ENGINE "));
            f.render_widget(footer, chunks[2]);

            let cursor_x = chunks[1].x + 1 + 7 + app.col as u16;
            let cursor_y = chunks[1].y + 1 + (app.row - app.scroll_y) as u16;
            f.set_cursor_position((cursor_x, cursor_y));
        })?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            if key.modifiers.contains(KeyModifiers::CONTROL) {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Char('s') => app.save(),
                    _ => {}
                }
                continue;
            }
            match key.code {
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
    }
    Ok(())
}
