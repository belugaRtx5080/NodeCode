use crate::app::App;
use nodecode_core::format::{format_bytes, format_commas};
use nodecode_core::stats::Period;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn draw_stats_screen(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(9),
            Constraint::Length(6),
            Constraint::Min(8),
            Constraint::Length(3),
        ])
        .split(f.area());

    render_top_banner(f, chunks[0]);
    render_period_cards(f, app, chunks[1]);
    render_selected_detail(f, app, chunks[2]);
    render_activity_chart(f, app, chunks[3]);
    render_bottom_bar(f, chunks[4]);
}

fn render_top_banner(f: &mut Frame, area: Rect) {
    let banner = Paragraph::new(" NODECODE TELEMETRY │ CODING STATS DASHBOARD ")
        .style(
            Style::default()
                .fg(Color::Rgb(147, 197, 253))
                .bg(Color::Rgb(10, 14, 23))
                .add_modifier(Modifier::BOLD),
        )
        .block(Block::default().borders(Borders::ALL).title(" STATS OVERVIEW "));
    f.render_widget(banner, area);
}

fn render_period_cards(f: &mut Frame, app: &App, area: Rect) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
        ])
        .split(area);

    let periods = [
        (Period::Hours24, " [1] 24 HOURS ", Color::Rgb(96, 165, 250)),
        (Period::Days7, " [2] 7 DAYS ", Color::Rgb(52, 211, 153)),
        (Period::Days30, " [3] 30 DAYS ", Color::Rgb(251, 191, 36)),
        (Period::AllTime, " [4] ALL TIME ", Color::Rgb(167, 139, 250)),
    ];

    for (i, (period, title, accent)) in periods.iter().enumerate() {
        let is_selected = app.selected_period == *period;
        let s = app.store.query(*period).unwrap_or_default();
        let border_color = if is_selected { *accent } else { Color::Rgb(51, 65, 85) };

        let lines = vec![
            Line::from(""),
            Line::from(vec![
                Span::styled(" Lines: ", Style::default().fg(Color::Rgb(148, 163, 184))),
                Span::styled(
                    format_commas(s.lines),
                    Style::default().fg(*accent).add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled(" Size:  ", Style::default().fg(Color::Rgb(148, 163, 184))),
                Span::styled(
                    format_bytes(s.bytes),
                    Style::default().fg(Color::Rgb(226, 232, 240)),
                ),
            ]),
        ];

        let card = Paragraph::new(lines)
            .style(Style::default().bg(Color::Rgb(8, 10, 16)))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(border_color))
                    .title(*title),
            );
        f.render_widget(card, cols[i]);
    }
}

fn render_selected_detail(f: &mut Frame, app: &App, area: Rect) {
    let s = app.store.query(app.selected_period).unwrap_or_default();
    let avg_lines = if s.saves > 0 { s.lines / s.saves } else { 0 };
    let avg_bytes = if s.saves > 0 { s.bytes / s.saves } else { 0 };

    let text = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled(" Active Window: ", Style::default().fg(Color::Rgb(148, 163, 184))),
            Span::styled(
                app.selected_period.label(),
                Style::default().fg(Color::Rgb(96, 165, 250)).add_modifier(Modifier::BOLD),
            ),
            Span::styled("   │   Total Saves: ", Style::default().fg(Color::Rgb(148, 163, 184))),
            Span::styled(format_commas(s.saves), Style::default().fg(Color::Rgb(226, 232, 240))),
            Span::styled("   │   Avg / Save: ", Style::default().fg(Color::Rgb(148, 163, 184))),
            Span::styled(
                format!("{} lines ({})", format_commas(avg_lines), format_bytes(avg_bytes)),
                Style::default().fg(Color::Rgb(52, 211, 153)),
            ),
        ]),
    ];

    let panel = Paragraph::new(text)
        .style(Style::default().bg(Color::Rgb(10, 14, 23)))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Rgb(96, 165, 250)))
                .title(" SELECTED PERIOD BREAKDOWN "),
        );
    f.render_widget(panel, area);
}

fn render_activity_chart(f: &mut Frame, app: &App, area: Rect) {
    let days = app.store.recent_days(7);
    let max_lines = days.iter().map(|(_, c)| *c).max().unwrap_or(1).max(1);
    let bar_max_width = area.width.saturating_sub(28) as usize;

    let mut rows = vec![Line::from("")];
    for (label, count) in days {
        let filled = ((count as u128 * bar_max_width as u128) / max_lines as u128) as usize;
        let bar = "█".repeat(filled.max(usize::from(count > 0)));
        rows.push(Line::from(vec![
            Span::styled(
                format!(" {:>6} │ ", label),
                Style::default().fg(Color::Rgb(148, 163, 184)),
            ),
            Span::styled(bar, Style::default().fg(Color::Rgb(52, 211, 153))),
            Span::styled(
                format!("  {} lines", format_commas(count)),
                Style::default().fg(Color::Rgb(226, 232, 240)),
            ),
        ]));
    }

    let chart = Paragraph::new(rows)
        .style(Style::default().bg(Color::Rgb(5, 5, 8)))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Rgb(51, 65, 85)))
                .title(" 7-DAY LINES WRITTEN ACTIVITY "),
        );
    f.render_widget(chart, area);
}

fn render_bottom_bar(f: &mut Frame, area: Rect) {
    let bar = Paragraph::new(" 1-4 / Left-Right: Select Period │ Ctrl+T or Esc: Return to Editor │ Ctrl+Q: Quit ")
        .style(Style::default().fg(Color::Rgb(52, 211, 153)).bg(Color::Rgb(10, 14, 23)))
        .block(Block::default().borders(Borders::ALL).title(" CONTROLS "));
    f.render_widget(bar, area);
}
