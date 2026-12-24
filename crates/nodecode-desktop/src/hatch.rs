use crate::theme::HATCH;
use egui::{Painter, Pos2, Rect, Shape, Stroke};

const HATCH_SPACING: f32 = 8.0;

pub fn draw_diagonal_hatch(painter: &Painter, rect: Rect) {
    let clip = painter.clip_rect().intersect(rect);
    if !clip.is_positive() {
        return;
    }
    let h = clip.height();
    let start = -h;
    let end = clip.width();
    let mut shapes: Vec<Shape> = Vec::new();
    let mut k = start;
    while k < end {
        let a = Pos2::new(clip.min.x + k, clip.min.y);
        let b = Pos2::new(clip.min.x + k + h, clip.max.y);
        shapes.push(Shape::line_segment([a, b], Stroke::new(1.0_f32, HATCH)));
        k += HATCH_SPACING;
    }
    let clipped = painter.with_clip_rect(clip);
    clipped.extend(shapes);
}
