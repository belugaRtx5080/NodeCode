use crate::camera3d::{key_translation, wrap_angle, OrbitCamera};
use crate::canvas::ViewportState;
use egui::{PointerButton, Rect, Response, Ui};

const MIN_CAM_DISTANCE: f32 = 35.0;
const MAX_CAM_DISTANCE: f32 = 25_000.0;

pub fn apply_canvas_input(
    ui: &Ui,
    response: &Response,
    rect: Rect,
    state: &mut ViewportState,
    is_3d: bool,
) -> bool {
    let primary_drag = response.dragged_by(PointerButton::Primary);
    let middle_drag = response.dragged_by(PointerButton::Middle);
    let secondary_drag = response.dragged_by(PointerButton::Secondary);
    let alt_down = ui.input(|i| i.modifiers.alt);
    let middle_down = ui.input(|i| i.pointer.button_down(PointerButton::Middle));
    let secondary_down = ui.input(|i| i.pointer.button_down(PointerButton::Secondary));
    let orbit_active = is_3d
        && (secondary_drag
            || middle_drag
            || (alt_down && primary_drag)
            || (response.hovered() && (middle_down || secondary_down)));
    let pointer_delta = ui.input(|i| i.pointer.delta());
    if orbit_active {
        state.target_yaw = wrap_angle(state.target_yaw + pointer_delta.x * 0.0075);
        state.target_pitch = wrap_angle(state.target_pitch - pointer_delta.y * 0.006);
        ui.ctx().request_repaint();
    } else if primary_drag {
        let delta = response.drag_delta();
        if is_3d {
            let cam = OrbitCamera::new(
                rect,
                state.yaw,
                state.pitch,
                state.cam_distance.max(1.0),
                state.cam_target,
            );
            state.target_cam_target += cam.pan_delta(delta);
            ui.ctx().request_repaint();
        } else {
            state.pan += delta;
            state.target_pan += delta;
            ui.ctx().request_repaint();
        }
    }
    if response.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll.abs() > 0.02 {
            if is_3d {
                let factor = (1.0 - scroll * 0.0016).clamp(0.72, 1.38);
                let old_d = state.target_distance.max(1.0);
                let new_d = (old_d * factor).clamp(MIN_CAM_DISTANCE, MAX_CAM_DISTANCE);
                let current_d = state.cam_distance.max(1.0);
                let ratio = new_d / current_d;
                if let Some(pointer) = ui.input(|i| i.pointer.hover_pos()) {
                    let pick_cam =
                        OrbitCamera::new(rect, state.yaw, state.pitch, current_d, state.cam_target);
                    if let Some(ground) = pick_cam.ground_point(pointer) {
                        state.target_cam_target = ground + (state.cam_target - ground) * ratio;
                    }
                }
                state.target_distance = new_d;
            } else {
                let factor = (1.0 + scroll * 0.0028).clamp(0.75, 1.35);
                let old_target = state.target_zoom;
                let new_target = (old_target * factor).clamp(0.3, 140.0);
                if let Some(pointer) = ui.input(|i| i.pointer.hover_pos()) {
                    let local_p = pointer - rect.min;
                    state.target_pan =
                        local_p - (local_p - state.target_pan) * (new_target / old_target);
                }
                state.target_zoom = new_target;
            }
        }
    }

    let dt = ui.input(|i| i.stable_dt).clamp(0.001, 0.05);
    if is_3d {
        let key_move = key_translation(ui, state.yaw, state.target_distance, dt);
        if key_move.length_sq() > 0.0 {
            state.target_cam_target += key_move;
            ui.ctx().request_repaint();
        }
    }
    let lerp_t = 1.0 - (-24.0 * dt).exp();
    let mut animating = false;
    if (state.zoom - state.target_zoom).abs() > 0.0003
        || (state.pan - state.target_pan).length() > 0.03
    {
        state.zoom += (state.target_zoom - state.zoom) * lerp_t;
        state.pan += (state.target_pan - state.pan) * lerp_t;
        animating = true;
    } else {
        state.zoom = state.target_zoom;
        state.pan = state.target_pan;
    }
    if is_3d {
        let cam_moving = (state.yaw - state.target_yaw).abs() > 0.0002
            || (state.pitch - state.target_pitch).abs() > 0.0002
            || (state.cam_distance - state.target_distance).abs() > 0.05
            || (state.cam_target - state.target_cam_target).length() > 0.03;
        if cam_moving {
            state.yaw += (state.target_yaw - state.yaw) * lerp_t;
            state.pitch += (state.target_pitch - state.pitch) * lerp_t;
            state.cam_distance += (state.target_distance - state.cam_distance) * lerp_t;
            state.cam_target += (state.target_cam_target - state.cam_target) * lerp_t;
            animating = true;
        } else {
            state.yaw = state.target_yaw;
            state.pitch = state.target_pitch;
            state.cam_distance = state.target_distance;
            state.cam_target = state.target_cam_target;
        }
    }
    animating
}
