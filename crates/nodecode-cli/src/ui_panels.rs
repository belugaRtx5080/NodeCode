use crate::app::{node_depth, App};
use crate::ffi::{fmt_mb_spaced, fmt_ms_spaced, fmt_size_spaced, fmt_u64_spaced};
use crate::theme::{panel_inner, title_span, ACCENT, BAR, BG_PANEL, DIM, MUTED, TEXT};
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::Frame;

pub fn draw_tree(frame: &mut Frame, area: Rect, app: &App) {
    frame.render_widget(Block::new().style(Style::default().bg(BG_PANEL)), area);
    let inner = panel_inner(area);
    let height = inner.height as usize;
    if height == 0 {
        return;
    }
    let mut lines = vec![Line::from(title_span("[ DIRECTORY TREE ]", true))];
    let list_h = height - 1;
    let total = app.rows.len();
    let selected_row = app.selected_row();
    let start = if list_h > 0 && total > list_h {
        selected_row.saturating_sub(list_h / 2).min(total - list_h)
    } else {
        0
    };
    let end = (start + list_h).min(total);
    let nodes = app.index.nodes_slice();
    if list_h > 0 && total == 0 {
        lines.push(Line::from(Span::styled(
            " no matching entries",
            Style::default().fg(DIM),
        )));
    }
    for row_pos in start..end {
        let node_idx = app.rows[row_pos];
        let Some(node) = nodes.get(node_idx) else {
            continue;
        };
        let depth = node_depth(nodes, node_idx);
        let indent = "  ".repeat(depth);
        let name = if node_idx == 0 {
            "root".to_string()
        } else if node.is_dir {
            format!("{}/", node.name_str())
        } else {
            node.name_str()
        };
        let marker = if row_pos == selected_row { "> " } else { "  " };
        let text = format!(
            "{}{}{}  |  {}",
            marker,
            indent,
            name,
            fmt_size_spaced(node.bytes)
        );
        let style = if row_pos == selected_row {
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

fn build_metrics_lines(app: &App, width: usize) -> Vec<Line<'static>> {
    let idx = &app.index;
    let compact = width < 51;
    let total_lines = idx.total_code_lines + idx.total_comment_lines + idx.total_blank_lines;
    let denom = total_lines.max(1) as f64;
    let code_pct = idx.total_code_lines as f64 / denom * 100.0;
    let comm_pct = idx.total_comment_lines as f64 / denom * 100.0;
    let blank_pct = idx.total_blank_lines as f64 / denom * 100.0;
    let mut lines: Vec<Line<'static>> = Vec::new();
    lines.push(Line::from(title_span("[ CODE METRICS ]", true)));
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
    lines.push(Line::from(vec![title_span("[ LANGUAGES ]", true)]));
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
        if compact {
            let short: String = name.chars().take(9).collect();
            let filled = ((ratio * 8.0).round() as usize).clamp(1, 8);
            let bar = format!("[{}{}]", "#".repeat(filled), " ".repeat(8 - filled));
            let text = format!(
                " {:<9} {:>10} ",
                short,
                fmt_mb_spaced(lang.bytes)
            );
            lines.push(Line::from(vec![
                Span::styled(text, Style::default().fg(TEXT)),
                Span::styled(bar, Style::default().fg(BAR)),
            ]));
        } else {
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
    }
    lines.push(Line::from(""));
    if let Some(node) = idx.nodes_slice().get(app.selected_node) {
        lines.push(section_line("[ SELECTED TILE ]"));
        lines.push(Line::from(Span::styled(
            format!(" {}", node.path_str()),
            Style::default().fg(TEXT),
        )));
        if !node.is_dir {
            if let Some(lang) = idx.langs[..idx.lang_count].get(node.lang_idx as usize) {
                lines.push(kv_line("Language", lang.name_str()));
            }
        }
        lines.push(kv_line(
            "Code/Cmt/Blk",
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
    lines.push(section_line("[ TREEMAP ]"));
    lines.push(kv_line("Visible Tiles", fmt_u64_spaced(app.tiles.len() as u64)));
    lines.push(kv_line(
        "View",
        if app.full_map {
            "FULL MAP".to_string()
        } else {
            "SPLIT".to_string()
        },
    ));
    let filter = if app.search_query.trim().is_empty() {
        "(none)".to_string()
    } else {
        app.search_query.clone()
    };
    lines.push(kv_line("Filter", filter));
    lines.push(Line::from(""));
    lines.push(section_line("[ STARTUP BREAKDOWN ]"));
    let t = idx.telemetry;
    lines.push(kv_line("Terminal Init", fmt_ms_spaced(t.init_ms)));
    lines.push(kv_line("FS Walk", fmt_ms_spaced(t.walk_fs_ms)));
    lines.push(kv_line("Line Parse", fmt_ms_spaced(t.parse_lines_ms)));
    lines.push(kv_line("Layout", fmt_ms_spaced(t.layout_ms)));
    lines.push(kv_line("Total", fmt_ms_spaced(t.total_ms)));
    lines
}

pub fn draw_metrics(frame: &mut Frame, area: Rect, app: &mut App) {
    frame.render_widget(Block::new().style(Style::default().bg(BG_PANEL)), area);
    let inner = panel_inner(area);
    let height = inner.height as usize;
    if height == 0 {
        return;
    }
    let mut lines = build_metrics_lines(app, inner.width as usize);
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
