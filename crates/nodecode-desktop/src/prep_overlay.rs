use crate::ffi::fmt_u64_spaced;
use crate::theme::{BG_CONTROL, BG_PANEL, BORDER, TEXT_ACTIVE, TEXT_MUTED};
use egui::{Align2, Color32, FontId, Pos2, Rect, Stroke, StrokeKind, Ui, Vec2};
use std::os::raw::c_void;
use std::sync::atomic::{AtomicU64, Ordering};

const BAR_FILL: Color32 = Color32::from_rgb(0x6C, 0x76, 0x92);

#[derive(Default)]
pub struct PrepProgress {
    stage: AtomicU64,
    done: AtomicU64,
    total: AtomicU64,
    lines: AtomicU64,
}

impl PrepProgress {
    pub fn start_walk(&self) {
        self.stage.store(1, Ordering::Relaxed);
        self.done.store(0, Ordering::Relaxed);
        self.total.store(0, Ordering::Relaxed);
        self.lines.store(0, Ordering::Relaxed);
    }

    pub fn start_layout(&self, total: u64, lines: u64) {
        self.stage.store(3, Ordering::Relaxed);
        self.done.store(0, Ordering::Relaxed);
        self.total.store(total, Ordering::Relaxed);
        self.lines.store(lines, Ordering::Relaxed);
    }

    pub fn finish(&self) {
        self.stage.store(0, Ordering::Relaxed);
    }

    pub fn is_active(&self) -> bool {
        self.stage.load(Ordering::Relaxed) != 0
    }

    pub fn stage(&self) -> u64 {
        self.stage.load(Ordering::Relaxed)
    }

    pub fn done(&self) -> u64 {
        self.done.load(Ordering::Relaxed)
    }

    pub fn total(&self) -> u64 {
        self.total.load(Ordering::Relaxed)
    }

    pub fn lines(&self) -> u64 {
        self.lines.load(Ordering::Relaxed)
    }
}

pub extern "C" fn progress_callback(
    user: *mut c_void,
    stage: u32,
    done: u64,
    total: u64,
    lines: u64,
) {
    if user.is_null() {
        return;
    }
    let progress = unsafe { &*(user as *const PrepProgress) };
    progress.stage.store(stage as u64, Ordering::Relaxed);
    progress.done.store(done, Ordering::Relaxed);
    progress.total.store(total, Ordering::Relaxed);
    if stage != 3 || lines > 0 {
        progress.lines.store(lines, Ordering::Relaxed);
    }
}

pub fn draw_preparing(ui: &Ui, area: Rect, progress: &PrepProgress) {
    let stage = progress.stage();
    if stage == 0 {
        return;
    }
    let done = progress.done();
    let total = progress.total();
    let lines = progress.lines();
    let width = (area.width() - 24.0).clamp(220.0, 380.0);
    let height = 78.0_f32.min((area.height() - 16.0).max(64.0));
    let block = Rect::from_center_size(area.center(), Vec2::new(width, height));
    let painter = ui.painter();
    painter.rect_filled(block, 1.0, BG_PANEL);
    painter.rect_stroke(
        block,
        1.0,
        Stroke::new(1.0_f32, BORDER),
        StrokeKind::Inside,
    );
    let left = block.min.x + 14.0;
    let right = block.max.x - 14.0;
    painter.text(
        Pos2::new(left, block.min.y + 14.0),
        Align2::LEFT_TOP,
        "Preparing code map",
        FontId::monospace(12.5),
        TEXT_ACTIVE,
    );
    let progress_text = match stage {
        1 => format!("{} files discovered", fmt_u64_spaced(done)),
        2 => format!("{} / {} files", fmt_u64_spaced(done), fmt_u64_spaced(total)),
        3 => format!("{} / {} blocks", fmt_u64_spaced(done), fmt_u64_spaced(done.max(total))),
        _ => format!("{} / {} files", fmt_u64_spaced(done), fmt_u64_spaced(total)),
    };
    painter.text(
        Pos2::new(left, block.min.y + 36.0),
        Align2::LEFT_TOP,
        progress_text,
        FontId::monospace(10.5),
        TEXT_MUTED,
    );
    painter.text(
        Pos2::new(right, block.min.y + 36.0),
        Align2::RIGHT_TOP,
        format!("{} lines", fmt_u64_spaced(lines)),
        FontId::monospace(10.5),
        TEXT_MUTED,
    );
    let track = Rect::from_min_size(
        Pos2::new(left, block.max.y - 18.0),
        Vec2::new((right - left).max(10.0), 2.0),
    );
    painter.rect_filled(track, 0.0, BG_CONTROL);
    let frac = if total > 0 {
        (done as f32 / total as f32).clamp(0.0, 1.0)
    } else {
        1.0
    };
    if total > 0 {
        let fill_w = (track.width() * frac).max(if done > 0 { 1.0 } else { 0.0 });
        let fill = Rect::from_min_size(track.min, Vec2::new(fill_w, 2.0));
        painter.rect_filled(fill, 0.0, BAR_FILL);
    } else {
        let t = ui.input(|i| i.time) as f32;
        let pulse_w = track.width() * 0.28;
        let pos = (t * 0.45).fract() * (track.width() - pulse_w).max(0.0);
        let fill = Rect::from_min_size(
            Pos2::new(track.min.x + pos, track.min.y),
            Vec2::new(pulse_w, 2.0),
        );
        painter.rect_filled(fill, 0.0, BAR_FILL);
    }
}
