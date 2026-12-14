#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchMatch {
    pub row: usize,
    pub col: usize,
    pub len: usize,
}

/// Finds all case-insensitive occurrences of `query` across `lines`.
pub fn find_all(lines: &[String], query: &str) -> Vec<SearchMatch> {
    if query.is_empty() {
        return Vec::new();
    }
    let needle = query.to_lowercase();
    let mut matches = Vec::new();

    for (row, line) in lines.iter().enumerate() {
        let hay = line.to_lowercase();
        let mut start = 0;
        while let Some(idx) = hay[start..].find(&needle) {
            let col = start + idx;
            matches.push(SearchMatch {
                row,
                col,
                len: needle.len(),
            });
            start = col + needle.len().max(1);
        }
    }
    matches
}
