use crate::app::{App, Focus};
use nodecode_core::format::{format_bytes, format_commas};
use nodecode_core::stats::Period;
use nodecode_core::syntax::{highlight_line, LineState, TokenKind};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

pub fn draw(f: &mut Frame, app: &mut App) {
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(3),
        ])
        .split(f.area());

    render_top_bar(f, app, main_chunks[0]);

    let body_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(28), Constraint::Min(10)])
        .split(main_chunks[1]);

    app.hitboxes.tree_area = body_chunks[0];
    render_tree(f, app, body_chunks[0]);
    render_right_panes(f, app, body_chunks[1]);
    render_footer(f, app, main_chunks[2]);
}

pub fn render_top_bar(f: &mut Frame, app: &mut App, area: Rect) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(14),
            Constraint::Length(9),
            Constraint::Length(9),
            Constraint::Length(9),
            Constraint::Length(9),
            Constraint::Length(10),
            Constraint::Length(9),
            Constraint::Length(9),
            Constraint::Length(9),
        ])
        .split(area);

    let file_label = app
        .buffer
        .path
        .as_ref()
        .and_then(|p| p.to_str())
        .unwrap_or("[untitled]");

    let info = format!(
        " NODECODE v0.0.9 │ {} │ {} lines ({}) ",
        file_label,
        format_commas(app.buffer.total_lines()),
        format_bytes(app.buffer.total_bytes())
    );
    let title_box = Paragraph::new(info)
        .style(Style::default().fg(Color::Rgb(147, 197, 253)).bg(Color::Rgb(10, 14, 23)))
        .block(Block::default().borders(Borders::ALL).title(" WORKSPACE "));
    f.render_widget(title_box, cols[0]);

    app.hitboxes.btn_new = cols[1];
    app.hitboxes.btn_find = cols[2];
    app.hitboxes.btn_files = cols[3];
    app.hitboxes.btn_stats = cols[4];
    app.hitboxes.btn_run = cols[5];
    app.hitboxes.btn_undo = cols[6];
    app.hitboxes.btn_save = cols[7];
    app.hitboxes.btn_quit = cols[8];

    draw_button(f, cols[1], " + NEW ", false, Color::Rgb(56, 189, 248));
    draw_button(f, cols[2], " FIND ", false, Color::Rgb(251, 191, 36));
    draw_button(f, cols[3], " FILES ", !app.show_stats && app.focus == Focus::Tree, Color::Rgb(96, 165, 250));
    draw_button(f, cols[4], " STATS ", app.show_stats, Color::Rgb(167, 139, 250));
    draw_button(f, cols[5], " RUN F5 ", false, Color::Rgb(52, 211, 153));
    draw_button(f, cols[6], " UNDO ", false, Color::Rgb(148, 163, 184));
    draw_button(f, cols[7], " SAVE ", false, Color::Rgb(251, 191, 36));
    draw_button(f, cols[8], " QUIT ", false, Color::Rgb(248, 113, 113));
}

fn draw_button(f: &mut Frame, area: Rect, label: &str, active: bool, accent: Color) {
    let style = if active {
        Style::default().fg(Color::Rgb(5, 5, 8)).bg(accent).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(accent).bg(Color::Rgb(10, 14, 23)).add_modifier(Modifier::BOLD)
    };
    let btn = Paragraph::new(label)
        .style(style)
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(accent)));
    f.render_widget(btn, area);
}

fn render_tree(f: &mut Frame, app: &App, area: Rect) {
    let lines: Vec<Line> = app
        .entries
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let indent = "  ".repeat(e.depth);
            let icon = if e.is_dir { "▸ " } else { "  " };
            let text = format!("{}{}{}", indent, icon, e.name);
            let style = if i == app.tree_idx {
                Style::default()
                    .fg(Color::Rgb(5, 5, 8))
                    .bg(Color::Rgb(96, 165, 250))
                    .add_modifier(Modifier::BOLD)
            } else if e.is_dir {
                Style::default().fg(Color::Rgb(147, 197, 253))
            } else {
                Style::default().fg(Color::Rgb(203, 213, 225))
            };
            Line::from(Span::styled(text, style))
        })
        .collect();

    let border_color = if app.focus == Focus::Tree {
        Color::Rgb(96, 165, 250)
    } else {
        Color::Rgb(51, 65, 85)
    };
    let widget = Paragraph::new(lines)
        .style(Style::default().bg(Color::Rgb(8, 10, 16)))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(border_color))
                .title(" FILES "),
        );
    f.render_widget(widget, area);
}

fn render_right_panes(f: &mut Frame, app: &mut App, area: Rect) {
    let right_chunks = if app.runner_output.is_some() {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(68), Constraint::Percentage(32)])
            .split(area)
    } else {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(100)])
            .split(area)
    };

    app.hitboxes.editor_area = right_chunks[0];
    let viewport_height = right_chunks[0].height.saturating_sub(2) as usize;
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

    let border_color = if app.focus == Focus::Editor {
        Color::Rgb(96, 165, 250)
    } else {
        Color::Rgb(51, 65, 85)
    };
    let editor = Paragraph::new(rendered_lines)
        .style(Style::default().bg(Color::Rgb(5, 5, 8)))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(border_color))
                .title(" EDITOR "),
        );
    f.render_widget(editor, right_chunks[0]);

    if let Some((ref title, ref out)) = app.runner_output {
        let runner = Paragraph::new(out.clone())
            .wrap(Wrap { trim: false })
            .style(Style::default().fg(Color::Rgb(226, 232, 240)).bg(Color::Rgb(10, 12, 18)))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Rgb(52, 211, 153)))
                    .title(title.as_str()),
            );
        f.render_widget(runner, right_chunks[1]);
    }

    if app.focus == Focus::Editor && app.modal.is_none() {
        let cursor_x = right_chunks[0].x + 1 + 7 + app.col as u16;
        let cursor_y = right_chunks[0].y + 1 + (app.row - app.scroll_y) as u16;
        f.set_cursor_position((cursor_x, cursor_y));
    }
}

fn render_footer(f: &mut Frame, app: &App, area: Rect) {
    let s24 = app.store.query(Period::Hours24).unwrap_or_default();
    let sall = app.store.query(Period::AllTime).unwrap_or_default();
    let text = format!(
        " {} │ 24h: {} ({}) │ All: {} ({}) ",
        app.status_msg,
        format_commas(s24.lines),
        format_bytes(s24.bytes),
        format_commas(sall.lines),
        format_bytes(sall.bytes),
    );
    let widget = Paragraph::new(text)
        .style(Style::default().fg(Color::Rgb(52, 211, 153)).bg(Color::Rgb(10, 14, 23)))
        .block(Block::default().borders(Borders::ALL).title(" STATS "));
    f.render_widget(widget, area);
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
