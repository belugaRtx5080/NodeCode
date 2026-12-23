use crate::ffi::{fmt_mb_spaced, fmt_u64_spaced, read_process_rss_mb};
use std::collections::VecDeque;

pub use crate::profiler_overlay::draw_profiler_overlay;

extern "C" {
    fn sysconf(name: i32) -> i64;
}

pub struct ProfilerState {
    frames: VecDeque<(f64, f64)>,
    graph: VecDeque<f64>,
    last_tick_ms: f64,
    last_bucket_ms: f64,
    bucket_sum_ms: f64,
    bucket_count: u32,
    last_cpu_sample_ms: f64,
    prev_cpu: Vec<(u64, u64)>,
    cores: Vec<f32>,
    prev_proc_ticks: u64,
    prev_proc_ms: f64,
    hz: f64,
    pub fps: f64,
    pub frame_ms: f64,
    pub low_1_fps: f64,
    pub low_01_fps: f64,
    pub longest_ms: f64,
    pub main_pct: f32,
    pub scanner_pct: f32,
    pub show_per_core: bool,
    pub gpu_textures: usize,
    pub glyph_atlases: usize,
    pub rss_bytes: u64,
}

impl ProfilerState {
    pub fn new() -> Self {
        let hz = unsafe { sysconf(2) };
        Self {
            frames: VecDeque::new(),
            graph: VecDeque::new(),
            last_tick_ms: 0.0,
            last_bucket_ms: 0.0,
            bucket_sum_ms: 0.0,
            bucket_count: 0,
            last_cpu_sample_ms: 0.0,
            prev_cpu: Vec::new(),
            cores: Vec::new(),
            prev_proc_ticks: 0,
            prev_proc_ms: 0.0,
            hz: if hz > 0 { hz as f64 } else { 100.0 },
            fps: 0.0,
            frame_ms: 0.0,
            low_1_fps: 0.0,
            low_01_fps: 0.0,
            longest_ms: 0.0,
            main_pct: 0.0,
            scanner_pct: 0.0,
            show_per_core: false,
            gpu_textures: 0,
            glyph_atlases: 0,
            rss_bytes: (read_process_rss_mb() * 1048576.0) as u64,
        }
    }

    pub fn record_frame(&mut self, now: f64, cpu_ms: f64) {
        if self.last_tick_ms <= 0.0 {
            self.last_tick_ms = now;
            self.last_bucket_ms = now;
            self.sample_cpu(now);
            return;
        }
        let dt = now - self.last_tick_ms;
        self.last_tick_ms = now;
        if dt <= 0.0 || dt > 1000.0 {
            self.sample_cpu(now);
            return;
        }
        self.frames.push_back((now, dt));
        while let Some(&(t, _)) = self.frames.front() {
            if t < now - 60000.0 {
                self.frames.pop_front();
            } else {
                break;
            }
        }
        self.bucket_sum_ms += dt;
        self.bucket_count += 1;
        if now - self.last_bucket_ms >= 500.0 {
            if self.bucket_count > 0 {
                self.graph.push_back(self.bucket_sum_ms / self.bucket_count as f64);
                if self.graph.len() > 120 {
                    self.graph.pop_front();
                }
            }
            self.bucket_sum_ms = 0.0;
            self.bucket_count = 0;
            self.last_bucket_ms = now;
            self.recompute_percentiles();
        }
        let cutoff = now - 500.0;
        let (mut sum, mut n) = (0.0_f64, 0_usize);
        for (t, ft) in &self.frames {
            if *t >= cutoff {
                sum += *ft;
                n += 1;
            }
        }
        self.frame_ms = if n > 0 { sum / n as f64 } else { dt };
        self.fps = if self.frame_ms > 0.001 { 1000.0 / self.frame_ms } else { 0.0 };
        let raw_main = ((cpu_ms / dt) * 100.0).clamp(0.0, 100.0) as f32;
        self.main_pct = self.main_pct * 0.75 + raw_main * 0.25;
        self.sample_cpu(now);
    }

    fn recompute_percentiles(&mut self) {
        let mut sorted: Vec<f64> = self.frames.iter().map(|(_, ft)| *ft).collect();
        self.longest_ms = sorted.iter().cloned().fold(0.0_f64, f64::max);
        sorted.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
        let len = sorted.len();
        if len == 0 {
            return;
        }
        let k1 = (((len as f64) * 0.01).ceil() as usize).clamp(1, len);
        let avg1 = sorted[..k1].iter().sum::<f64>() / k1 as f64;
        self.low_1_fps = if avg1 > 0.001 { 1000.0 / avg1 } else { 0.0 };
        let k01 = (((len as f64) * 0.001).ceil() as usize).clamp(1, len);
        let avg01 = sorted[..k01].iter().sum::<f64>() / k01 as f64;
        self.low_01_fps = if avg01 > 0.001 { 1000.0 / avg01 } else { 0.0 };
    }

    fn sample_cpu(&mut self, now: f64) {
        if self.last_cpu_sample_ms > 0.0 && now - self.last_cpu_sample_ms < 250.0 {
            return;
        }
        let first = self.last_cpu_sample_ms <= 0.0;
        self.last_cpu_sample_ms = now;
        let cur = read_cpu_stat();
        if first || self.prev_cpu.len() != cur.len() {
            self.cores = vec![0.0; cur.len()];
        } else {
            let mut loads = Vec::with_capacity(cur.len());
            for (i, (total, idle)) in cur.iter().enumerate() {
                let (pt, pidle) = self.prev_cpu[i];
                let dt = total.saturating_sub(pt);
                let di = idle.saturating_sub(pidle);
                let pct = if dt > 0 {
                    (dt.saturating_sub(di) as f32 / dt as f32) * 100.0
                } else {
                    self.cores.get(i).copied().unwrap_or(0.0)
                };
                loads.push(pct.clamp(0.0, 100.0));
            }
            self.cores = loads;
        }
        self.prev_cpu = cur;
        let ticks = read_process_ticks();
        if self.prev_proc_ms > 0.0 {
            let elapsed = now - self.prev_proc_ms;
            if elapsed > 1.0 {
                let d = ticks.saturating_sub(self.prev_proc_ticks) as f64;
                let proc_pct = (d / self.hz * 1000.0 / elapsed * 100.0) as f32;
                self.scanner_pct = (proc_pct - self.main_pct).clamp(0.0, 100.0);
            }
        }
        self.prev_proc_ticks = ticks;
        self.prev_proc_ms = now;
        self.rss_bytes = (read_process_rss_mb() * 1048576.0) as u64;
    }
}

fn read_cpu_stat() -> Vec<(u64, u64)> {
    let mut out = Vec::new();
    if let Ok(text) = std::fs::read_to_string("/proc/stat") {
        for line in text.lines() {
            let mut it = line.split_whitespace();
            let name = it.next().unwrap_or("");
            if !name.starts_with("cpu") || name == "cpu" {
                continue;
            }
            let vals: Vec<u64> = it.filter_map(|v| v.parse().ok()).collect();
            if vals.len() < 5 {
                continue;
            }
            let idle = vals[3] + vals.get(4).copied().unwrap_or(0);
            let total = vals.iter().take(8).sum::<u64>();
            out.push((total, idle));
        }
    }
    out
}

fn read_process_ticks() -> u64 {
    if let Ok(text) = std::fs::read_to_string("/proc/self/stat") {
        if let Some(pos) = text.rfind(')') {
            let fields: Vec<&str> = text[pos + 1..].split_whitespace().collect();
            if fields.len() > 12 {
                let ut = fields[11].parse::<u64>().unwrap_or(0);
                let st = fields[12].parse::<u64>().unwrap_or(0);
                return ut + st;
            }
        }
    }
    0
}

pub fn fmt_size_spaced(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        return fmt_mb_spaced(bytes);
    }
    let kb = bytes as f64 / 1024.0;
    let whole = kb.trunc() as u64;
    let frac = ((kb - whole as f64) * 100.0).round() as u64;
    if frac >= 100 {
        format!("{}.00 KB", fmt_u64_spaced(whole + 1))
    } else {
        format!("{}.{:02} KB", fmt_u64_spaced(whole), frac)
    }
}

pub fn graph_points(state: &ProfilerState) -> &VecDeque<f64> {
    &state.graph
}

pub fn core_loads(state: &ProfilerState) -> &[f32] {
    &state.cores
}
