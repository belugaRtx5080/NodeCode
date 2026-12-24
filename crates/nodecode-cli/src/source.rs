use std::collections::HashMap;
use std::io::Read;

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

pub fn cached_lines<'a>(
    cache: &'a mut HashMap<String, Vec<String>>,
    path: &str,
) -> &'a [String] {
    if !cache.contains_key(path) {
        let lines = load_lines(path);
        cache.insert(path.to_string(), lines);
    }
    cache.get(path).map(|v| v.as_slice()).unwrap_or(&[])
}
