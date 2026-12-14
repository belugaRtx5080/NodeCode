use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Period {
    Hours24,
    Days7,
    Days30,
    AllTime,
}

impl Period {
    pub fn label(&self) -> &'static str {
        match self {
            Period::Hours24 => "24h",
            Period::Days7 => "7d",
            Period::Days30 => "30d",
            Period::AllTime => "All Time",
        }
    }

    pub fn cutoff_seconds(&self, now: u64) -> u64 {
        match self {
            Period::Hours24 => now.saturating_sub(86_400),
            Period::Days7 => now.saturating_sub(86_400 * 7),
            Period::Days30 => now.saturating_sub(86_400 * 30),
            Period::AllTime => 0,
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct PeriodSummary {
    pub lines: u64,
    pub bytes: u64,
    pub saves: u64,
}

pub struct StatsStore {
    log_path: PathBuf,
}

impl StatsStore {
    pub fn default_store() -> std::io::Result<Self> {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        let dir = PathBuf::from(home).join(".local/share/nodecode/stats");
        fs::create_dir_all(&dir)?;
        Ok(Self {
            log_path: dir.join("events.log"),
        })
    }

    pub fn record(&self, lines: u64, bytes: u64) -> std::io::Result<()> {
        if lines == 0 && bytes == 0 {
            return Ok(());
        }
        let now = now_unix();
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)?;
        writeln!(file, "{} {} {}", now, lines, bytes)
    }

    pub fn query(&self, period: Period) -> std::io::Result<PeriodSummary> {
        if !self.log_path.exists() {
            return Ok(PeriodSummary::default());
        }
        let now = now_unix();
        let cutoff = period.cutoff_seconds(now);
        let file = fs::File::open(&self.log_path)?;
        let mut summary = PeriodSummary::default();

        for line in BufReader::new(file).lines().map_while(Result::ok) {
            let mut parts = line.split_whitespace();
            let (Some(ts), Some(l), Some(b)) = (parts.next(), parts.next(), parts.next()) else {
                continue;
            };
            if let (Ok(ts), Ok(l), Ok(b)) = (ts.parse::<u64>(), l.parse::<u64>(), b.parse::<u64>())
                && ts >= cutoff
            {
                summary.lines = summary.lines.saturating_add(l);
                summary.bytes = summary.bytes.saturating_add(b);
                summary.saves = summary.saves.saturating_add(1);
            }
        }
        Ok(summary)
    }

    /// Returns line counts for the last `days` 24-hour buckets (oldest -> newest).
    pub fn recent_days(&self, days: usize) -> Vec<(String, u64)> {
        let mut buckets = vec![0u64; days];
        if self.log_path.exists()
            && let Ok(file) = fs::File::open(&self.log_path)
        {
            let now = now_unix();
            for line in BufReader::new(file).lines().map_while(Result::ok) {
                let mut parts = line.split_whitespace();
                let (Some(ts), Some(l)) = (parts.next(), parts.next()) else {
                    continue;
                };
                if let (Ok(ts), Ok(l)) = (ts.parse::<u64>(), l.parse::<u64>()) {
                    let age_days = (now.saturating_sub(ts) / 86_400) as usize;
                    if age_days < days {
                        let idx = days - 1 - age_days;
                        buckets[idx] = buckets[idx].saturating_add(l);
                    }
                }
            }
        }

        buckets
            .into_iter()
            .enumerate()
            .map(|(i, count)| {
                let offset = days - 1 - i;
                let label = if offset == 0 {
                    "Today".to_string()
                } else {
                    format!("-{}d", offset)
                };
                (label, count)
            })
            .collect()
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

impl Period {
    pub fn next(self) -> Self {
        match self {
            Period::Hours24 => Period::Days7,
            Period::Days7 => Period::Days30,
            Period::Days30 => Period::AllTime,
            Period::AllTime => Period::Hours24,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Period::Hours24 => Period::AllTime,
            Period::Days7 => Period::Hours24,
            Period::Days30 => Period::Days7,
            Period::AllTime => Period::Days30,
        }
    }
}
