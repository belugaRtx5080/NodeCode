use crate::app::{node_depth, App};
use crate::ffi::{fmt_mb_spaced, fmt_ms_spaced, fmt_size_spaced, fmt_u64_spaced};
use ratatui::layout::{Constraint, Direction, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::Frame;

const BG: Color = Color::Rgb(0x0C, 0x0D, 0x10); const BG_BAR: Color = Color::Rgb(0x10, 0x11, 0x14);
const BG_PANEL: Color = Color::Rgb(0x12, 0x13, 0x17); const BORDER: Color = Color::Rgb(0x1E, 0x20, 0x28);
const ACCENT: Color = Color::Rgb(0x3B, 0x42, 0x68); const TEXT: Color = Color::Rgb(0xE6, 0xE8, 0xF0);
const MUTED: Color = Color::Rgb(0x8A, 0x8F, 0xA8); const DIM: Color = Color::Rgb(0x58, 0x5D, 0x6C);
const BAR: Color = Color::Rgb(0x5C, 0x64, 0x80);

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
    let mid = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(42),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .split(chunks[1]);
    draw_tree(frame, mid[0], app);
    frame.render_widget(Block::new().style(Style::default().bg(BORDER)), mid[1]);
    draw_metrics(frame, mid[2], app);
    draw_footer(frame, chunks[2], app);
}

fn panel_inner(area: Rect) -> Rect {
    area.inner(Margin {
        horizontal: 1,
        vertical: 0,
    })
}

fn title_span(text: &str, active: bool) -> Span<'static> {
    let style = if active {
        Style::default()
            .fg(TEXT)
            .bg(ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(MUTED).add_modifier(Modifier::BOLD)
    };
    Span::styled(format!(" {} ", text), style)
}

fn draw_header(frame: &mut Frame, area: Rect, app: &App) {
    frame.render_widget(Block::new().style(Style::default().bg(BG_BAR)), area);
    let inner = panel_inner(area);
    let idx = &app.index;
    let mut line1 = vec![
        Span::styled(
            " NODECODE TUI v1.0.0 ",
            Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
        ),
        Span::styled(" | ", Style::default().fg(DIM)),
        title_span("[ DIRECTORY ]", app.active_panel == 0),
        Span::styled(" ", Style::default()),
        title_span("[ METRICS ]", app.active_panel == 1),
    ];
    if app.search_mode {
        line1.push(Span::styled("  / search active", Style::default().fg(MUTED)));
    }
    let summary = format!(
        " {}  |  {} files  |  {} code  |  {}",
        app.focused_path(),
        fmt_u64_spaced(idx.total_files),
        fmt_u64_spaced(idx.total_code_lines),
        fmt_mb_spaced(idx.total_bytes)
    );
    let lines = vec![
        Line::from(line1),
        Line::from(Span::styled(summary, Style::default().fg(MUTED))),
    ];
    frame.render_widget(Paragraph::new(lines), inner);
}

fn draw_tree(frame: &mut Frame, area: Rect, app: &App) {
    frame.render_widget(Block::new().style(Style::default().bg(BG_PANEL)), area);
    let inner = panel_inner(area);
    let height = inner.height as usize;
    if height == 0 {
        return;
    }
    let nodes = app.index.nodes_slice();
    let mut lines: Vec<Line<'static>> = Vec::new();
    lines.push(Line::from(vec![title_span(
        "[ DIRECTORY TREE ]",
        app.active_panel == 0,
    )]));
    let list_h = height.saturating_sub(1);
    let total = app.rows.len();
    let start = if list_h > 0 && total > list_h {
        app.selected
            .saturating_sub(list_h / 2)
            .min(total - list_h)
    } else {
        0
    };
    let end = (start + list_h).min(total);
    for row_pos in start..end {
        let node_idx = app.rows[row_pos];
        let node = &nodes[node_idx];
        let depth = node_depth(nodes, node_idx);
        let indent = "  ".repeat(depth);
        let name = if node_idx == 0 {
            "root".to_string()
        } else if node.is_dir {
            format!("{}/", node.name_str())
        } else {
            node.name_str()
        };
        let marker = if row_pos == app.selected { "> " } else { "  " };
        let text = format!(
            "{}{}{}  |  {}",
            marker,
            indent,
            name,
            fmt_size_spaced(node.bytes)
        );
        let style = if row_pos == app.selected {
            Style::default()
                .fg(TEXT)
                .bg(ACCENT)
                .add_modifier(Modifier::BOLD)
        } else if node.is_dir {
            Style::default().fg(MUTED)
        } else {
            Style::default().fg(DIM)
        };
        lines.push(Line::from(Span::styled(text, style)));
    }
    frame.render_widget(Paragraph::new(lines), inner);
}

fn kv_line(label: &str, value: String) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!(" {:<18}", label), Style::default().fg(MUTED)),
        Span::styled(value, Style::default().fg(TEXT).add_modifier(Modifier::BOLD)),
    ])
}

fn section_line(text: &str) -> Line<'static> {
    Line::from(Span::styled(
        format!(" {}", text),
        Style::default().fg(TEXT).bg(ACCENT).add_modifier(Modifier::BOLD),
    ))
}

fn build_metrics_lines(app: &App) -> Vec<Line<'static>> {
    let idx = &app.index;
    let total_lines = idx.total_code_lines + idx.total_comment_lines + idx.total_blank_lines;
    let denom = total_lines.max(1) as f64;
    let code_pct = idx.total_code_lines as f64 / denom * 100.0;
    let comm_pct = idx.total_comment_lines as f64 / denom * 100.0;
    let blank_pct = idx.total_blank_lines as f64 / denom * 100.0;
    let mut lines: Vec<Line<'static>> = Vec::new();
    lines.push(Line::from(vec![title_span(
        "[ CODE METRICS ]",
        app.active_panel == 1,
    )]));
    lines.push(kv_line("Total Size", fmt_mb_spaced(idx.total_bytes)));
    lines.push(kv_line(
        "Files / Dirs",
        format!(
            "{} / {}",
            fmt_u64_spaced(idx.total_files),
            fmt_u64_spaced(idx.total_dirs)
        ),
    ));
    lines.push(kv_line(
        "Pure Code",
        format!("{} ({:.1}%)", fmt_u64_spaced(idx.total_code_lines), code_pct),
    ));
    lines.push(kv_line(
        "Comments",
        format!(
            "{} ({:.1}%)",
            fmt_u64_spaced(idx.total_comment_lines),
            comm_pct
        ),
    ));
    lines.push(kv_line(
        "Blanks",
        format!("{} ({:.1}%)", fmt_u64_spaced(idx.total_blank_lines), blank_pct),
    ));
    lines.push(Line::from(""));
    lines.push(section_line("[ LANGUAGES ]"));
    let max_bytes = idx.langs[..idx.lang_count]
        .iter()
        .map(|l| l.bytes)
        .max()
        .unwrap_or(1)
        .max(1);
    for i in 0..idx.lang_count {
        let lang = &idx.langs[i];
        let name = lang.name_str();
        let ratio = (lang.bytes as f32 / max_bytes as f32).clamp(0.0, 1.0);
        let filled = ((ratio * 12.0).round() as usize).clamp(1, 12);
        let bar = format!("[{}{}]", "#".repeat(filled), " ".repeat(12 - filled));
        let text = format!(
            " {:<11} {:>9}  {:>11}  ",
            name,
            fmt_u64_spaced(lang.code_lines),
            fmt_mb_spaced(lang.bytes)
        );
        lines.push(Line::from(vec![
            Span::styled(text, Style::default().fg(TEXT)),
            Span::styled(bar, Style::default().fg(BAR)),
        ]));
    }
    lines.push(Line::from(""));
    if let Some(&node_idx) = app.rows.get(app.selected) {
        if app.active_panel == 0 {
            if let Some(node) = idx.nodes_slice().get(node_idx) {
                lines.push(section_line("[ SELECTED NODE ]"));
                lines.push(Line::from(Span::styled(
                    format!(" {}", node.path_str()),
                    Style::default().fg(TEXT),
                )));
                lines.push(kv_line(
                    "Code / Comm / Blank",
                    format!(
                        "{} / {} / {}",
                        fmt_u64_spaced(node.code_lines),
                        fmt_u64_spaced(node.comment_lines),
                        fmt_u64_spaced(node.blank_lines)
                    ),
                ));
                lines.push(kv_line("Weight", fmt_size_spaced(node.bytes)));
                lines.push(Line::from(""));
            }
        }
    }
    lines.push(section_line("[ STARTUP BREAKDOWN ]"));
    let t = idx.telemetry;
    lines.push(kv_line("Terminal Init", fmt_ms_spaced(t.init_ms)));
    lines.push(kv_line("FS Walk", fmt_ms_spaced(t.walk_fs_ms)));
    lines.push(kv_line("Line Parse", fmt_ms_spaced(t.parse_lines_ms)));
    lines.push(kv_line("Layout", fmt_ms_spaced(t.layout_ms)));
    lines.push(kv_line("Total", fmt_ms_spaced(t.total_ms)));
    lines
}

fn draw_metrics(frame: &mut Frame, area: Rect, app: &mut App) {
    frame.render_widget(Block::new().style(Style::default().bg(BG_PANEL)), area);
    let inner = panel_inner(area);
    let height = inner.height as usize;
    if height == 0 {
        return;
    }
    let mut lines = build_metrics_lines(app);
    if lines.len() > height {
        let max_scroll = lines.len() - height;
        if app.metrics_scroll > max_scroll {
            app.metrics_scroll = max_scroll;
        }
        let start = app.metrics_scroll;
        lines = lines[start..start + height].to_vec();
    } else {
        app.metrics_scroll = 0;
    }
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
        let hints = if app.active_panel == 0 {
            " Up/Down or j/k navigate  |  Enter drill-down  |  Backspace up  |  Tab switch panel  |  / search  |  q quit"
        } else {
            " Up/Down or j/k scroll metrics  |  Backspace up  |  Tab switch panel  |  / search  |  q quit"
        };
        Line::from(Span::styled(hints, Style::default().fg(MUTED)))
    };
    frame.render_widget(Paragraph::new(line), inner);
}
