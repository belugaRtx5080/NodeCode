use std::collections::HashMap;
use std::io::Read;

const MAX_CACHE_FILES: usize = 64;
const MAX_CACHE_BYTES: usize = 16 * 1024 * 1024;
const EMPTY_LINES: &[String] = &[];

struct CacheEntry {
    lines: Vec<String>,
    bytes: usize,
    last_used: u64,
}

pub struct SourceCache {
    entries: HashMap<String, CacheEntry>,
    total_bytes: usize,
    clock: u64,
}

impl Default for SourceCache {
    fn default() -> Self {
        Self::new()
    }
}

impl SourceCache {
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
            total_bytes: 0,
            clock: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn bytes(&self) -> usize {
        self.total_bytes
    }

    pub fn peek(&self, path: &str) -> Option<&[String]> {
        self.entries
            .get(path)
            .map(|entry| entry.lines.as_slice())
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.total_bytes = 0;
        self.clock = 0;
    }

    pub fn lines(&mut self, path: &str) -> &[String] {
        self.clock = self.clock.wrapping_add(1);
        let tick = self.clock;
        if !self.entries.contains_key(path) {
            let lines = load_lines(path);
            let bytes = entry_bytes(path, &lines);
            self.total_bytes += bytes;
            self.entries.insert(
                path.to_string(),
                CacheEntry {
                    lines,
                    bytes,
                    last_used: tick,
                },
            );
            self.evict(path);
        }
        match self.entries.get_mut(path) {
            Some(entry) => {
                entry.last_used = tick;
                entry.lines.as_slice()
            }
            None => EMPTY_LINES,
        }
    }

    fn evict(&mut self, keep: &str) {
        while self.entries.len() > MAX_CACHE_FILES || self.total_bytes > MAX_CACHE_BYTES {
            let mut victim: Option<String> = None;
            let mut oldest = u64::MAX;
            for (key, entry) in &self.entries {
                if key == keep && self.entries.len() > 1 {
                    continue;
                }
                if entry.last_used <= oldest {
                    oldest = entry.last_used;
                    victim = Some(key.clone());
                }
            }
            let Some(key) = victim else {
                break;
            };
            if let Some(entry) = self.entries.remove(&key) {
                self.total_bytes = self.total_bytes.saturating_sub(entry.bytes);
            }
        }
    }
}

fn entry_bytes(path: &str, lines: &Vec<String>) -> usize {
    let vec_bytes = lines.capacity() * std::mem::size_of::<String>();
    let text_bytes: usize = lines.iter().map(|line| line.capacity()).sum();
    path.len() + vec_bytes + text_bytes + std::mem::size_of::<CacheEntry>()
}

fn load_lines(path: &str) -> Vec<String> {
    match std::fs::File::open(path) {
        Ok(file) => {
            let mut limited = file.take(160 * 1024);
            let mut buf = Vec::new();
            if limited.read_to_end(&mut buf).is_err() {
                Vec::new()
            } else if buf.iter().take(512).any(|b| *b == 0) {
                Vec::new()
            } else {
                String::from_utf8_lossy(&buf)
                    .lines()
                    .take(1024)
                    .map(|l| l.replace('\t', "    "))
                    .collect()
            }
        }
        Err(_) => Vec::new(),
    }
}
