use crate::app::{App, ModalMode};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

pub fn draw_modal(f: &mut Frame, app: &App) {
    let Some(mode) = app.modal else { return };

    let title = match mode {
        ModalMode::NewFile => " NEW FILE PATH (Enter: Create │ Esc: Cancel) ",
        ModalMode::Find => " FIND IN FILE (Enter: Next Match │ Esc: Close) ",
    };

    let area = centered_rect(56, 3, f.area());
    f.render_widget(Clear, area);

    let box_widget = Paragraph::new(format!(" > {}_", app.modal_input))
        .style(
            Style::default()
                .fg(Color::Rgb(251, 191, 36))
                .bg(Color::Rgb(10, 14, 23))
                .add_modifier(Modifier::BOLD),
        )
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Rgb(251, 191, 36)))
                .title(title),
        );
    f.render_widget(box_widget, area);
}

fn centered_rect(percent_x: u16, height: u16, r: Rect) -> Rect {
    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(40),
            Constraint::Length(height),
            Constraint::Min(0),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vert[1])[1]
}
