use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_float, c_void};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

pub const MAX_LANGS: usize = 32;
pub const MAX_PATH_LEN: usize = 1024;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct LangStats {
    pub name: [c_char; 32],
    pub files: u64,
    pub code_lines: u64,
    pub comment_lines: u64,
    pub blank_lines: u64,
    pub bytes: u64,
}

impl LangStats {
    pub fn name_str(&self) -> String {
        unsafe { CStr::from_ptr(self.name.as_ptr()).to_string_lossy().into_owned() }
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct FileNode {
    pub path: [c_char; MAX_PATH_LEN],
    pub name: [c_char; 256],
    pub parent_idx: u32,
    pub lang_idx: u32,
    pub code_lines: u64,
    pub comment_lines: u64,
    pub blank_lines: u64,
    pub bytes: u64,
    pub max_line_cols: u32,
    pub total_lines: u32,
    pub is_dir: bool,
    pub x: c_float,
    pub y: c_float,
    pub w: c_float,
    pub h: c_float,
    pub grid_cols: u32,
    pub grid_rows_per_col: u32,
    pub grid_line_h: c_float,
    pub grid_col_w: c_float,
}

impl FileNode {
    pub fn name_str(&self) -> String {
        unsafe { CStr::from_ptr(self.name.as_ptr()).to_string_lossy().into_owned() }
    }

    pub fn path_str(&self) -> String {
        unsafe { CStr::from_ptr(self.path.as_ptr()).to_string_lossy().into_owned() }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct StartupTelemetry {
    pub init_ms: f64,
    pub walk_fs_ms: f64,
    pub parse_lines_ms: f64,
    pub layout_ms: f64,
    pub total_ms: f64,
}

#[repr(C)]
pub struct ProjectIndex {
    pub nodes: *mut FileNode,
    pub node_count: usize,
    pub node_capacity: usize,
    pub langs: [LangStats; MAX_LANGS],
    pub lang_count: usize,
    pub total_files: u64,
    pub total_dirs: u64,
    pub total_code_lines: u64,
    pub total_comment_lines: u64,
    pub total_blank_lines: u64,
    pub total_bytes: u64,
    pub skipped_binary: u64,
    pub skipped_oversized: u64,
    pub symlink_count: u64,
    pub telemetry: StartupTelemetry,
    pub live_files_scanned: AtomicU64,
    pub live_lines_scanned: AtomicU64,
    pub is_scanning: AtomicBool,
    pub quad_nodes: *mut c_void,
    pub quad_entries: *mut c_void,
    pub quad_node_count: usize,
    pub quad_node_capacity: usize,
    pub quad_entry_count: usize,
    pub quad_entry_capacity: usize,
}

unsafe impl Send for ProjectIndex {}
unsafe impl Sync for ProjectIndex {}

pub type ProgressCallback = extern "C" fn(*mut c_void, u32, u64, u64, u64);

extern "C" {
    pub fn now_ms() -> f64;
    pub fn project_index_init(idx: *mut ProjectIndex);
    pub fn project_index_free(idx: *mut ProjectIndex);
    pub fn project_scan_directory(idx: *mut ProjectIndex, root_path: *const c_char) -> bool;
    pub fn project_scan_directory_progress(
        idx: *mut ProjectIndex,
        root_path: *const c_char,
        progress: Option<ProgressCallback>,
        user: *mut c_void,
    ) -> bool;
    pub fn project_compute_layout(idx: *mut ProjectIndex, width: c_float, height: c_float);
    pub fn project_compute_layout_area(
        idx: *mut ProjectIndex,
        width: c_float,
        height: c_float,
        area_all: bool,
    );
    pub fn project_compute_layout_ex(
        idx: *mut ProjectIndex,
        width: c_float,
        height: c_float,
        area_all: bool,
        progress: Option<ProgressCallback>,
        user: *mut c_void,
    );
    pub fn project_query_visible(
        idx: *const ProjectIndex,
        vx: c_float,
        vy: c_float,
        vw: c_float,
        vh: c_float,
        scale_x: c_float,
        scale_y: c_float,
        out: *mut u32,
        max_out: usize,
    ) -> usize;
}

impl ProjectIndex {
    pub fn new_boxed() -> Box<Self> {
        let mut b = Box::new(unsafe { std::mem::zeroed::<Self>() });
        unsafe { project_index_init(b.as_mut()) };
        b
    }

    pub fn scan(&mut self, root: &str) -> bool {
        if let Ok(c_path) = CString::new(root) {
            unsafe { project_scan_directory(self, c_path.as_ptr()) }
        } else {
            false
        }
    }

    pub fn scan_with_progress(
        &mut self,
        root: &str,
        progress: Option<ProgressCallback>,
        user: *mut c_void,
    ) -> bool {
        if let Ok(c_path) = CString::new(root) {
            unsafe { project_scan_directory_progress(self, c_path.as_ptr(), progress, user) }
        } else {
            false
        }
    }

    pub fn compute_layout(&mut self, w: f32, h: f32) {
        unsafe { project_compute_layout(self, w, h) };
    }

    pub fn compute_layout_area(&mut self, w: f32, h: f32, area_all: bool) {
        unsafe { project_compute_layout_area(self, w, h, area_all) };
    }

    pub fn compute_layout_with_progress(
        &mut self,
        w: f32,
        h: f32,
        area_all: bool,
        progress: Option<ProgressCallback>,
        user: *mut c_void,
    ) {
        unsafe { project_compute_layout_ex(self, w, h, area_all, progress, user) };
    }

    pub fn query_visible(
        &self,
        vx: f32,
        vy: f32,
        vw: f32,
        vh: f32,
        scale_x: f32,
        scale_y: f32,
        out: &mut [u32],
    ) -> usize {
        unsafe {
            project_query_visible(
                self,
                vx,
                vy,
                vw,
                vh,
                scale_x,
                scale_y,
                out.as_mut_ptr(),
                out.len(),
            )
        }
    }

    pub fn nodes_slice(&self) -> &[FileNode] {
        if self.nodes.is_null() || self.node_count == 0 {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(self.nodes, self.node_count) }
        }
    }

    pub fn is_scanning_now(&self) -> bool {
        self.is_scanning.load(Ordering::Relaxed)
    }
}

impl Drop for ProjectIndex {
    fn drop(&mut self) {
        unsafe { project_index_free(self) };
    }
}

pub fn fmt_u64_spaced(val: u64) -> String {
    let s = val.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

pub fn fmt_fixed2_spaced(value: f64) -> String {
    let v = value.max(0.0);
    let mut whole = v.trunc() as u64;
    let mut frac = ((v - whole as f64) * 100.0).round() as u64;
    if frac >= 100 {
        whole += 1;
        frac = 0;
    }
    format!("{}.{:02}", fmt_u64_spaced(whole), frac)
}

pub fn fmt_mb_spaced(bytes: u64) -> String {
    format!("{} MB", fmt_fixed2_spaced(bytes as f64 / (1024.0 * 1024.0)))
}

pub fn fmt_kb_spaced(bytes: u64) -> String {
    format!("{} KB", fmt_fixed2_spaced(bytes as f64 / 1024.0))
}

pub fn fmt_size_metric(bytes: u64) -> String {
    let b = bytes as f64;
    let kb = 1024.0_f64;
    let mb = kb * 1024.0;
    let gb = mb * 1024.0;
    if b >= gb {
        format!("{} GiB", fmt_fixed2_spaced(b / gb))
    } else if b >= mb {
        format!("{} MB", fmt_fixed2_spaced(b / mb))
    } else {
        format!("{} KB", fmt_fixed2_spaced(b / kb))
    }
}

pub fn fmt_size_human(bytes: u64) -> String {
    let b = bytes as f64;
    let kb = 1024.0_f64;
    let mb = kb * 1024.0;
    let gb = mb * 1024.0;
    if b >= gb {
        format!("{} GiB", fmt_fixed2_spaced(b / gb))
    } else if b >= mb {
        format!("{} MB", fmt_fixed2_spaced(b / mb))
    } else if b >= kb {
        format!("{} KB", fmt_fixed2_spaced(b / kb))
    } else {
        format!("{} B", fmt_u64_spaced(bytes))
    }
}

pub fn fmt_ms_spaced(ms: f64) -> String {
    format!("{} ms", fmt_fixed2_spaced(ms))
}

pub fn read_process_rss_mb() -> f64 {
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                let kb_str = rest.trim().trim_end_matches("kB").trim();
                if let Ok(kb) = kb_str.parse::<f64>() {
                    return kb / 1024.0;
                }
            }
        }
    }
    0.0
}
