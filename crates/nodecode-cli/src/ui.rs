use crate::app::App;
use crate::ffi::{fmt_mb_spaced, fmt_size_spaced, fmt_u64_spaced};
use crate::theme::{
    panel_inner, title_span, ACCENT, BG, BG_BAR, BG_VIEW, BORDER, DIM, MUTED, TEXT,
};
use crate::treemap_tui;
use crate::ui_panels::{draw_metrics, draw_tree};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::Frame;

pub fn draw(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    frame.render_widget(Block::new().style(Style::default().bg(BG)), area);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(area);
    draw_header(frame, chunks[0], app);
    if app.full_map {
        draw_map_panel(frame, chunks[1], app, true);
    } else {
        draw_split(frame, chunks[1], app);
    }
    draw_footer(frame, chunks[2], app);
}

fn draw_split(frame: &mut Frame, area: Rect, app: &mut App) {
    if area.width < 30 || area.height < 3 {
        draw_map_panel(frame, area, app, false);
        return;
    }
    let usable = area.width.saturating_sub(2);
    let tree_w = (((usable as u32 * 22) / 100) as u16)
        .clamp(16, 28)
        .min(usable.saturating_sub(24));
    let metrics_w = (((usable as u32 * 32) / 100) as u16)
        .clamp(26, 40)
        .min(usable.saturating_sub(tree_w + 12));
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(tree_w),
            Constraint::Length(1),
            Constraint::Min(12),
            Constraint::Length(1),
            Constraint::Length(metrics_w),
        ])
        .split(area);
    draw_tree(frame, chunks[0], app);
    frame.render_widget(Block::new().style(Style::default().bg(BORDER)), chunks[1]);
    draw_map_panel(frame, chunks[2], app, false);
    frame.render_widget(Block::new().style(Style::default().bg(BORDER)), chunks[3]);
    draw_metrics(frame, chunks[4], app);
}

fn draw_map_panel(frame: &mut Frame, area: Rect, app: &mut App, full: bool) {
    frame.render_widget(Block::new().style(Style::default().bg(BG_VIEW)), area);
    let inner = panel_inner(area);
    if inner.height == 0 || inner.width == 0 {
        return;
    }
    let title_area = Rect::new(inner.x, inner.y, inner.width, 1);
    let mut spans = vec![
        title_span("[ 2D TREEMAP ]", true),
        Span::styled(" ", Style::default()),
        Span::styled(app.focused_path(), Style::default().fg(MUTED)),
    ];
    if let Some(node) = app.index.nodes_slice().get(app.selected_node) {
        let name = if node.is_dir {
            format!("{}/", node.name_str())
        } else {
            node.name_str()
        };
        spans.push(Span::styled("  |  ", Style::default().fg(DIM)));
        spans.push(Span::styled(
            name,
            Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::styled(
            format!(" {}", fmt_size_spaced(node.bytes)),
            Style::default().fg(MUTED),
        ));
    }
    if full {
        spans.push(Span::styled("  |  FULL MAP", Style::default().fg(DIM)));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), title_area);
    if inner.height > 1 {
        let map_area = Rect::new(inner.x, inner.y + 1, inner.width, inner.height - 1);
        treemap_tui::draw_map(frame.buffer_mut(), map_area, app);
    }
}

fn draw_header(frame: &mut Frame, area: Rect, app: &App) {
    frame.render_widget(Block::new().style(Style::default().bg(BG_BAR)), area);
    let inner = panel_inner(area);
    let idx = &app.index;
    let view = if app.full_map {
        "[ FULL MAP ]"
    } else {
        "[ SPLIT ]"
    };
    let mut spans = vec![
        Span::styled(
            " NodeCode TUI v2.7.0 ",
            Style::default()
                .fg(TEXT)
                .bg(ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" | ", Style::default().fg(DIM)),
        Span::styled(format!("{} ", view), Style::default().fg(MUTED)),
    ];
    if !app.search_query.trim().is_empty() {
        spans.push(Span::styled(
            format!(" filter: {} ", app.search_query),
            Style::default().fg(TEXT),
        ));
    }
    let total_lines = idx.total_code_lines + idx.total_comment_lines + idx.total_blank_lines;
    let summary = format!(
        " {} files  |  {} dirs  |  {} lines  |  {} code  |  {}",
        fmt_u64_spaced(idx.total_files),
        fmt_u64_spaced(idx.total_dirs),
        fmt_u64_spaced(total_lines),
        fmt_u64_spaced(idx.total_code_lines),
        fmt_mb_spaced(idx.total_bytes)
    );
    let lines = vec![
        Line::from(spans),
        Line::from(Span::styled(summary, Style::default().fg(MUTED))),
    ];
    frame.render_widget(Paragraph::new(lines), inner);
}

fn draw_footer(frame: &mut Frame, area: Rect, app: &App) {
    frame.render_widget(Block::new().style(Style::default().bg(BG_BAR)), area);
    let inner = panel_inner(area);
    let line = if app.search_mode {
        Line::from(Span::styled(
            format!(
                " SEARCH: {}_   Enter apply | Esc cancel",
                app.search_query
            ),
            Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
        ))
    } else {
        let hints = if app.full_map {
            " Arrows/hjkl select  |  +/- zoom  |  WASD/Shift+Arrows pan  |  Enter focus  |  Backspace out  |  Tab split  |  / filter  |  q quit"
        } else {
            " Arrows/hjkl select  |  +/- zoom  |  WASD/Shift+Arrows pan  |  Enter focus  |  Backspace out  |  Tab full map  |  PgUp/PgDn metrics  |  q quit"
        };
        Line::from(Span::styled(hints, Style::default().fg(MUTED)))
    };
    frame.render_widget(Paragraph::new(line), inner);
}
