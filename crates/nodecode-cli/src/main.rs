use nodecode_core::buffer::TextBuffer;
use nodecode_core::format::{format_bytes, format_commas};
use nodecode_core::stats::{Period, StatsStore};
use nodecode_core::syntax::{highlight_line, LineState, TokenKind};
use std::env;
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();
    let store = StatsStore::default_store().expect("Failed to init stats store");

    match args.get(1).map(String::as_str) {
        Some("stats") | None => print_stats(&store),
        Some("log") => {
            let lines: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
            let bytes: u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
            store.record(lines, bytes).expect("Failed to record stats");
            println!(
                "Recorded +{} lines ({})",
                format_commas(lines),
                format_bytes(bytes)
            );
        }
        Some("view") => {
            let Some(path) = args.get(2) else {
                eprintln!("Usage: nodecode view <file>");
                std::process::exit(1);
            };
            view_file(path);
        }
        Some(cmd) => {
            eprintln!("Unknown command: {cmd}");
            eprintln!("Usage: nodecode [stats | view <file> | log <lines> <bytes>]");
            std::process::exit(1);
        }
    }
}

fn print_stats(store: &StatsStore) {
    let periods = [
        Period::Hours24,
        Period::Days7,
        Period::Days30,
        Period::AllTime,
    ];
    println!("┌──────────┬──────────────────────┬────────────────┐");
    println!("│ Period   │ Lines Written        │ Total Size     │");
    println!("├──────────┼──────────────────────┼────────────────┤");
    for p in periods {
        let s = store.query(p).unwrap_or_default();
        println!(
            "│ {:<8} │ {:>20} │ {:>14} │",
            p.label(),
            format_commas(s.lines),
            format_bytes(s.bytes)
        );
    }
    println!("└──────────┴──────────────────────┴────────────────┘");
}

fn color_ansi(kind: TokenKind) -> &'static str {
    match kind {
        TokenKind::Keyword => "\x1b[38;2;96;165;250m",    // Ice Blue
        TokenKind::Type => "\x1b[38;2;52;211;153m",       // Emerald
        TokenKind::StringLit => "\x1b[38;2;251;191;36m",  // Amber
        TokenKind::Number => "\x1b[38;2;244;114;182m",    // Pink
        TokenKind::Comment => "\x1b[38;2;107;114;128m",   // Muted Gray
        TokenKind::Function => "\x1b[38;2;167;139;250m",  // Violet
        TokenKind::Operator => "\x1b[38;2;148;163;184m",  // Slate
        TokenKind::Plain => "\x1b[0m",
    }
}

fn render_highlighted(line: &str, state: LineState, ext: &str) -> (String, LineState) {
    let (spans, next_state) = highlight_line(line, state, ext);
    let mut out = String::new();
    for span in spans {
        out.push_str(color_ansi(span.kind));
        out.push_str(&line[span.start..span.end]);
    }
    out.push_str("\x1b[0m");
    (out, next_state)
}

fn view_file(path: &str) {
    let buf = match TextBuffer::from_file(path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Error opening {path}: {e}");
            std::process::exit(1);
        }
    };
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("rs");

    println!(
        "┌─ {} ── {} lines ── {} ─┐",
        path,
        format_commas(buf.total_lines()),
        format_bytes(buf.total_bytes())
    );
    let mut state = LineState::Normal;
    for (idx, line) in buf.lines.iter().take(30).enumerate() {
        let (colored, next_state) = render_highlighted(line, state, ext);
        state = next_state;
        println!("│ \x1b[90m{:>4}\x1b[0m │ {}", idx + 1, colored);
    }
    if buf.lines.len() > 30 {
        println!(
            "│  ... │ ({} more lines)",
            format_commas((buf.lines.len() - 30) as u64)
        );
    }
    println!("└──────┴──────────────────────────────────────────┘");
}
