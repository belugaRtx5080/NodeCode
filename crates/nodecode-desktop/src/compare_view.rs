use crate::camera3d::{fit_distance, key_translation, wrap_angle, OrbitCamera};
use crate::canvas::ViewportState;
use crate::colormode::ColorMode;
use crate::compare::CompareState;
use crate::ffi::{fmt_mb_spaced, fmt_u64_spaced};
use crate::lod::DrawStats;
use crate::render2d::draw_scene_2d;
use crate::render3d::draw_scene_3d;
use crate::theme::{BG_VIEWPORT, BORDER, TEXT_ACTIVE, TEXT_MUTED};
use egui::{FontId, PointerButton, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};
use std::sync::Arc;

#[derive(Clone, Copy)]
struct MasterSnap {
    is_3d: bool, zoom: f32, pan: Vec2, yaw: f32, pitch: f32,
    cam_distance: f32, cam_target: Vec2, target_distance: f32, color_mode: ColorMode,
}

fn handle_shared_input(ui: &mut Ui, response: &Response, rect: Rect, master: &mut ViewportState, dt: f32) {
    let primary = response.dragged_by(PointerButton::Primary);
    let middle = response.dragged_by(PointerButton::Middle);
    let secondary = response.dragged_by(PointerButton::Secondary);
    let middle_down = ui.input(|i| i.pointer.button_down(PointerButton::Middle));
    let secondary_down = ui.input(|i| i.pointer.button_down(PointerButton::Secondary));
    let orbit_active = master.is_3d
        && (secondary || middle || (response.hovered() && (middle_down || secondary_down)));
    let delta = ui.input(|i| i.pointer.delta());
    if orbit_active {
        master.target_yaw = wrap_angle(master.target_yaw + delta.x * 0.0075);
        master.target_pitch = wrap_angle(master.target_pitch - delta.y * 0.006);
        ui.ctx().request_repaint();
    } else if primary {
        let drag = response.drag_delta();
        if master.is_3d {
            let cam = OrbitCamera::new(
                rect,
                master.yaw,
                master.pitch,
                master.cam_distance.max(1.0),
                Vec2::ZERO,
            );
            master.target_cam_target += cam.pan_delta(drag);
        } else {
            master.pan += drag;
            master.target_pan += drag;
        }
        ui.ctx().request_repaint();
    }
    if response.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll.abs() > 0.02 {
            if master.is_3d {
                let factor = (1.0 - scroll * 0.0016).clamp(0.72, 1.38);
                let new_d = (master.target_distance.max(1.0) * factor).clamp(35.0, 50_000.0);
                master.target_distance = new_d;
            } else {
                let factor = (1.0 + scroll * 0.0028).clamp(0.75, 1.35);
                let old_target = master.target_zoom;
                let new_target = (old_target * factor).clamp(0.25, 12.0);
                if let Some(pointer) = ui.input(|i| i.pointer.hover_pos()) {
                    let local_p = pointer - rect.min;
                    master.target_pan =
                        local_p - (local_p - master.target_pan) * (new_target / old_target);
                }
                master.target_zoom = new_target;
            }
        }
    }
    if master.is_3d {
        let key_move = key_translation(ui, master.yaw, master.target_distance, dt);
        if key_move.length_sq() > 0.0 {
            master.target_cam_target += key_move;
            ui.ctx().request_repaint();
        }
    }
    let lerp_t = 1.0 - (-24.0 * dt).exp();
    let zoom_moving = (master.zoom - master.target_zoom).abs() > 0.0003 || (master.pan - master.target_pan).length() > 0.03;
    if zoom_moving {
        master.zoom += (master.target_zoom - master.zoom) * lerp_t;
        master.pan += (master.target_pan - master.pan) * lerp_t;
    } else {
        master.zoom = master.target_zoom;
        master.pan = master.target_pan;
    }
    if master.is_3d {
        let moving = (master.yaw - master.target_yaw).abs() > 0.0002 || (master.pitch - master.target_pitch).abs() > 0.0002
            || (master.cam_distance - master.target_distance).abs() > 0.05 || (master.cam_target - master.target_cam_target).length() > 0.03;
        if moving {
            master.yaw += (master.target_yaw - master.yaw) * lerp_t;
            master.pitch += (master.target_pitch - master.pitch) * lerp_t;
            master.cam_distance += (master.target_distance - master.cam_distance) * lerp_t;
            master.cam_target += (master.target_cam_target - master.cam_target) * lerp_t;
        } else {
            master.yaw = master.target_yaw;
            master.pitch = master.target_pitch;
            master.cam_distance = master.target_distance;
            master.cam_target = master.target_cam_target;
        }
    }
    if zoom_moving {
        ui.ctx().request_repaint();
    }
}

fn draw_waiting(painter: &egui::Painter, rect: Rect, title: &str, subtitle: &str) {
    let clip = painter.clip_rect().intersect(rect);
    if !clip.is_positive() {
        return;
    }
    let clipped = painter.with_clip_rect(clip);
    clipped.text(rect.min + Vec2::new(10.0, 28.0), egui::Align2::LEFT_TOP, title, FontId::monospace(12.0), TEXT_ACTIVE);
    clipped.text(rect.min + Vec2::new(10.0, 48.0), egui::Align2::LEFT_TOP, subtitle, FontId::monospace(11.0), TEXT_MUTED);
}

pub fn draw_compare_center(ui: &mut Ui, state: &mut CompareState) {
    let available = ui.available_size().max(Vec2::ZERO);
    if available.x <= 2.0 || available.y <= 2.0 {
        return;
    }
    let (response, painter) = ui.allocate_painter(available, Sense::click_and_drag());
    let rect = response.rect;
    painter.rect_filled(rect, 0.0, BG_VIEWPORT);
    let dt = ui.input(|i| i.stable_dt).clamp(0.001, 0.05);
    handle_shared_input(ui, &response, rect, &mut state.master, dt);
    let project_count = state.projects.len();
    if project_count == 0 {
        draw_waiting(&painter, rect, "COMPARE MODE", "Add project paths in the left sidebar.");
        return;
    }
    for project in &mut state.projects {
        if let Ok(guard) = project.index.try_lock() {
            if !guard.is_scanning_now() {
                let loc = guard.total_code_lines + guard.total_comment_lines + guard.total_blank_lines;
                let weight = if loc > 0 { loc } else { guard.total_bytes.max(1) };
                project.weight = weight.max(1);
            }
        }
    }
    let max_weight = state.projects.iter().map(|p| p.weight).max().unwrap_or(1).max(1);
    let gap = 1.0_f32;
    let col_w = ((rect.width() - gap * (project_count as f32 - 1.0)) / project_count as f32).max(32.0);
    let header_h = 24.0_f32;
    let first_view_w = (col_w - 12.0).max(16.0);
    let first_view_h = (rect.height() - header_h - 12.0).max(16.0);
    to_fit_if_needed(state, first_view_w, first_view_h);
    let master = state.master.clone_snapshot();
    for i in 0..project_count {
        let x0 = rect.min.x + i as f32 * (col_w + gap);
        let col_rect = Rect::from_min_size(Pos2::new(x0, rect.min.y), Vec2::new(col_w, rect.height()));
        painter.rect_stroke(
            col_rect,
            0.0,
            Stroke::new(1.0_f32, BORDER),
            StrokeKind::Inside,
        );
        let view_rect = Rect::from_min_size(
            Pos2::new(x0 + 6.0, rect.min.y + header_h),
            Vec2::new((col_w - 12.0).max(16.0), (rect.height() - header_h - 6.0).max(16.0)),
        );
        let project = &mut state.projects[i];
        let scale = ((project.weight as f64 / max_weight as f64).sqrt() as f32).clamp(0.18, 1.0);
        let target_size = Vec2::new(
            (view_rect.width() * scale).max(24.0),
            (view_rect.height() * scale).max(24.0),
        );
        let index_arc = Arc::clone(&project.index);
        let guard_result = index_arc.try_lock();
        if let Ok(mut guard) = guard_result {
            if guard.is_scanning_now() {
                draw_waiting(&painter, col_rect, &project.name, "Indexing...");
                ui.ctx().request_repaint();
                continue;
            }
            if (target_size - project.layout_size).length() > 1.0 {
                guard.compute_layout(target_size.x, target_size.y);
                project.layout_size = target_size;
            }
            let loc = guard.total_code_lines + guard.total_comment_lines + guard.total_blank_lines;
            let title = format!(
                "{}  |  {} loc  |  {}",
                project.path,
                fmt_u64_spaced(loc),
                fmt_mb_spaced(guard.total_bytes)
            );
            let header_clip = painter.clip_rect().intersect(col_rect);
            painter.with_clip_rect(header_clip).text(
                Pos2::new(x0 + 6.0, rect.min.y + header_h * 0.5),
                egui::Align2::LEFT_CENTER,
                title,
                FontId::monospace(9.5),
                TEXT_ACTIVE,
            );
            let pv = &mut project.viewport;
            pv.reset_view();
            pv.is_3d = master.is_3d;
            pv.zoom = master.zoom;
            pv.target_zoom = master.zoom;
            pv.pan = master.pan + (view_rect.size() - project.layout_size) * 0.5;
            pv.target_pan = pv.pan;
            pv.yaw = master.yaw;
            pv.pitch = master.pitch;
            pv.cam_distance = master.cam_distance;
            pv.cam_target = master.cam_target;
            pv.target_yaw = master.yaw;
            pv.target_pitch = master.pitch;
            pv.target_distance = master.target_distance;
            pv.target_cam_target = master.cam_target;
            pv.color_mode = master.color_mode;
            let clipped = painter.with_clip_rect(view_rect);
            let mut stats = DrawStats::default();
            if master.is_3d {
                let center = Vec2::new(
                    project.layout_size.x * 0.5,
                    project.layout_size.y * 0.5,
                ) + master.cam_target;
                let cam = OrbitCamera::new(
                    view_rect,
                    master.yaw,
                    master.pitch,
                    master.cam_distance.max(1.0),
                    center,
                );
                let langs = &guard.langs[..guard.lang_count];
                draw_scene_3d(
                    &clipped,
                    view_rect,
                    &cam,
                    guard.nodes_slice(),
                    langs,
                    pv,
                    None,
                    None,
                    None,
                    "",
                    false,
                    &mut stats,
                );
            } else {
                let langs = &guard.langs[..guard.lang_count];
                draw_scene_2d(
                    &clipped,
                    view_rect,
                    guard.nodes_slice(),
                    langs,
                    pv,
                    None,
                    None,
                    None,
                    "",
                    false,
                    &mut stats,
                );
            }
        } else {
            draw_waiting(&painter, col_rect, &project.name, "Loading...");
            ui.ctx().request_repaint();
        }
    }
}

fn to_fit_if_needed(state: &mut CompareState, view_w: f32, view_h: f32) {
    if state.master.target_distance <= 0.0 && state.master.cam_distance <= 0.0 {
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(view_w, view_h));
        let fit = fit_distance(view_w, view_h, rect);
        state.master.cam_distance = fit;
        state.master.target_distance = fit;
    }
}

impl ViewportState {
    fn clone_snapshot(&self) -> MasterSnap {
        MasterSnap {
            is_3d: self.is_3d, zoom: self.zoom, pan: self.pan, yaw: self.yaw, pitch: self.pitch,
            cam_distance: self.cam_distance, cam_target: self.cam_target,
            target_distance: self.target_distance, color_mode: self.color_mode,
        }
    }
}
