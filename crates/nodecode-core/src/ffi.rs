use crate::buffer::TextBuffer;
use crate::format::{format_bytes, format_commas};
use crate::stats::{Period, StatsStore};
use crate::syntax::{highlight_line, LineState, TokenKind};
use std::ffi::{c_char, c_int, CStr};
use std::path::Path;
use std::slice;

pub struct NcSession {
    buffer: TextBuffer,
    store: Option<StatsStore>,
    ext: String,
}

#[repr(C)]
pub struct NcPeriodSummary {
    pub lines: u64,
    pub bytes: u64,
    pub saves: u64,
}

fn write_c_str(text: &str, out_buf: *mut c_char, max_len: usize) -> usize {
    if out_buf.is_null() || max_len == 0 {
        return 0;
    }
    let bytes = text.as_bytes();
    let copy_len = bytes.len().min(max_len - 1);
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), out_buf as *mut u8, copy_len);
        *out_buf.add(copy_len) = 0;
    }
    copy_len
}

#[unsafe(no_mangle)]
pub extern "C" fn nc_session_new(path: *const c_char) -> *mut NcSession {
    let store = StatsStore::default_store().ok();
    let (buffer, ext) = if !path.is_null()
        && let Ok(c_str) = unsafe { CStr::from_ptr(path) }.to_str()
        && !c_str.is_empty()
    {
        let ext = Path::new(c_str)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("rs")
            .to_string();
        let buf = TextBuffer::from_file(c_str).unwrap_or_else(|_| {
            let mut b = TextBuffer::empty();
            b.path = Some(c_str.into());
            b
        });
        (buf, ext)
    } else {
        let mut b = TextBuffer::empty();
        b.path = Some("scratch.rs".into());
        (b, "rs".into())
    };

    Box::into_raw(Box::new(NcSession { buffer, store, ext }))
}

#[unsafe(no_mangle)]
pub extern "C" fn nc_session_free(session: *mut NcSession) {
    if !session.is_null() {
        unsafe { drop(Box::from_raw(session)) };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn nc_total_lines(session: *const NcSession) -> u64 {
    if session.is_null() { return 0; }
    unsafe { (*session).buffer.total_lines() }
}

#[unsafe(no_mangle)]
pub extern "C" fn nc_total_bytes(session: *const NcSession) -> u64 {
    if session.is_null() { return 0; }
    unsafe { (*session).buffer.total_bytes() }
}

#[unsafe(no_mangle)]
pub extern "C" fn nc_get_line(
    session: *const NcSession,
    row: usize,
    out_buf: *mut c_char,
    max_len: usize,
) -> usize {
    if session.is_null() { return 0; }
    let s = unsafe { &*session };
    match s.buffer.lines.get(row) {
        Some(line) => write_c_str(line, out_buf, max_len),
        None => write_c_str("", out_buf, max_len),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn nc_insert_char(
    session: *mut NcSession,
    row: usize,
    col: usize,
    codepoint: u32,
) -> usize {
    if session.is_null() { return col; }
    let Some(ch) = char::from_u32(codepoint) else { return col; };
    unsafe { (*session).buffer.insert_char(row, col, ch) }
}

#[unsafe(no_mangle)]
pub extern "C" fn nc_insert_newline(
    session: *mut NcSession,
    row: usize,
    col: usize,
    out_row: *mut usize,
    out_col: *mut usize,
) {
    if session.is_null() { return; }
    let (r, c) = unsafe { (*session).buffer.insert_newline(row, col) };
    if !out_row.is_null() { unsafe { *out_row = r; } }
    if !out_col.is_null() { unsafe { *out_col = c; } }
}

#[unsafe(no_mangle)]
pub extern "C" fn nc_backspace(
    session: *mut NcSession,
    row: usize,
    col: usize,
    out_row: *mut usize,
    out_col: *mut usize,
) {
    if session.is_null() { return; }
    let (r, c) = unsafe { (*session).buffer.backspace(row, col) };
    if !out_row.is_null() { unsafe { *out_row = r; } }
    if !out_col.is_null() { unsafe { *out_col = c; } }
}

#[unsafe(no_mangle)]
pub extern "C" fn nc_save(session: *mut NcSession) -> c_int {
    if session.is_null() { return -1; }
    let s = unsafe { &mut *session };
    match s.buffer.save() {
        Ok((lines, bytes)) => {
            if let Some(ref store) = s.store {
                let _ = store.record(lines, bytes);
            }
            0
        }
        Err(_) => -1,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn nc_highlight_line(
    session: *const NcSession,
    row: usize,
    out_kinds: *mut u8,
    max_len: usize,
) -> usize {
    if session.is_null() || out_kinds.is_null() || max_len == 0 { return 0; }
    let s = unsafe { &*session };
    let Some(line) = s.buffer.lines.get(row) else { return 0; };

    let mut state = LineState::Normal;
    for prev in &s.buffer.lines[..row] {
        let (_, next) = highlight_line(prev, state, &s.ext);
        state = next;
    }
    let (spans, _) = highlight_line(line, state, &s.ext);
    let out = unsafe { slice::from_raw_parts_mut(out_kinds, max_len) };

    for span in spans {
        let code = match span.kind {
            TokenKind::Plain => 0,
            TokenKind::Keyword => 1,
            TokenKind::Type => 2,
            TokenKind::StringLit => 3,
            TokenKind::Number => 4,
            TokenKind::Comment => 5,
            TokenKind::Function => 6,
            TokenKind::Operator => 7,
        };
        for idx in span.start..span.end.min(max_len) {
            out[idx] = code;
        }
    }
    line.len().min(max_len)
}

#[unsafe(no_mangle)]
pub extern "C" fn nc_query_stats(session: *const NcSession, period: u8) -> NcPeriodSummary {
    if session.is_null() {
        return NcPeriodSummary { lines: 0, bytes: 0, saves: 0 };
    }
    let p = match period {
        0 => Period::Hours24,
        1 => Period::Days7,
        2 => Period::Days30,
        _ => Period::AllTime,
    };
    let s = unsafe { &*session };
    let summary = s.store.as_ref().and_then(|st| st.query(p).ok()).unwrap_or_default();
    NcPeriodSummary {
        lines: summary.lines,
        bytes: summary.bytes,
        saves: summary.saves,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn nc_format_commas(value: u64, out_buf: *mut c_char, max_len: usize) -> usize {
    write_c_str(&format_commas(value), out_buf, max_len)
}

#[unsafe(no_mangle)]
pub extern "C" fn nc_format_bytes(bytes: u64, out_buf: *mut c_char, max_len: usize) -> usize {
    write_c_str(&format_bytes(bytes), out_buf, max_len)
}

#[unsafe(no_mangle)]
pub extern "C" fn nc_extract_range(
    session: *const NcSession,
    r1: usize,
    c1: usize,
    r2: usize,
    c2: usize,
    out_buf: *mut c_char,
    max_len: usize,
) -> usize {
    if session.is_null() { return 0; }
    let text = unsafe { (*session).buffer.extract_range(r1, c1, r2, c2) };
    write_c_str(&text, out_buf, max_len)
}

#[unsafe(no_mangle)]
pub extern "C" fn nc_delete_range(
    session: *mut NcSession,
    r1: usize,
    c1: usize,
    r2: usize,
c2: usize,
out_row: *mut usize,
out_col: *mut usize,
) {
if session.is_null() { return; }
let (r, c) = unsafe { (*session).buffer.delete_range(r1, c1, r2, c2) };
if !out_row.is_null() { unsafe { *out_row = r; } }
if !out_col.is_null() { unsafe { *out_col = c; } }
}
#[unsafe(no_mangle)]
pub extern "C" fn nc_insert_text(
session: *mut NcSession,
row: usize,
col: usize,
text: *const c_char,
out_row: *mut usize,
out_col: *mut usize,
) {
if session.is_null() || text.is_null() { return; }
let Ok(s) = unsafe { CStr::from_ptr(text) }.to_str() else { return; };
let (r, c) = unsafe { (*session).buffer.insert_text(row, col, s) };
if !out_row.is_null() { unsafe { *out_row = r; } }
if !out_col.is_null() { unsafe { *out_col = c; } }
}

#[repr(C)]
pub struct NcSearchMatch {
    pub row: usize,
    pub col: usize,
    pub len: usize,
}

#[unsafe(no_mangle)]
pub extern "C" fn nc_undo(
    session: *mut NcSession,
    cur_row: usize,
    cur_col: usize,
    out_row: *mut usize,
    out_col: *mut usize,
) -> c_int {
    if session.is_null() { return 0; }
    if let Some((r, c)) = unsafe { (*session).buffer.undo(cur_row, cur_col) } {
        if !out_row.is_null() { unsafe { *out_row = r; } }
        if !out_col.is_null() { unsafe { *out_col = c; } }
        return 1;
    }
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn nc_redo(
    session: *mut NcSession,
    cur_row: usize,
    cur_col: usize,
    out_row: *mut usize,
    out_col: *mut usize,
) -> c_int {
    if session.is_null() { return 0; }
    if let Some((r, c)) = unsafe { (*session).buffer.redo(cur_row, cur_col) } {
        if !out_row.is_null() { unsafe { *out_row = r; } }
        if !out_col.is_null() { unsafe { *out_col = c; } }
        return 1;
    }
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn nc_find_all(
    session: *const NcSession,
    query: *const c_char,
    out_matches: *mut NcSearchMatch,
    max_matches: usize,
) -> usize {
    if session.is_null() || query.is_null() || out_matches.is_null() || max_matches == 0 {
        return 0;
    }
    let Ok(q) = unsafe { CStr::from_ptr(query) }.to_str() else { return 0; };
    let matches = crate::search::find_all(unsafe { &(*session).buffer.lines }, q);
    let count = matches.len().min(max_matches);
    let out = unsafe { slice::from_raw_parts_mut(out_matches, count) };
    for (i, m) in matches.into_iter().take(count).enumerate() {
        out[i] = NcSearchMatch { row: m.row, col: m.col, len: m.len };
    }
    count
}
