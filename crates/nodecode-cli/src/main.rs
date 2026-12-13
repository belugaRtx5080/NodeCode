use nodecode_core::buffer::TextBuffer;
use nodecode_core::format::{format_bytes, format_commas};
use nodecode_core::stats::{Period, StatsStore};
use std::env;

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

fn view_file(path: &str) {
    let buf = match TextBuffer::from_file(path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Error opening {path}: {e}");
            std::process::exit(1);
        }
    };
    println!(
        "┌─ {} ── {} lines ── {} ─┐",
        path,
        format_commas(buf.total_lines()),
        format_bytes(buf.total_bytes())
    );
    for (idx, line) in buf.lines.iter().take(25).enumerate() {
        println!("│ {:>4} │ {}", idx + 1, line);
    }
    if buf.lines.len() > 25 {
        println!(
            "│  ... │ ({} more lines)",
            format_commas((buf.lines.len() - 25) as u64)
        );
    }
    println!("└──────┴──────────────────────────────────────────┘");
}
