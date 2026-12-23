use egui::{Pos2, Rect, Ui, Vec2};

pub fn wrap_angle(angle: f32) -> f32 {
    let two_pi = std::f32::consts::TAU;
    (angle + std::f32::consts::PI).rem_euclid(two_pi) - std::f32::consts::PI
}

pub fn key_translation(ui: &Ui, yaw: f32, distance: f32, dt: f32) -> Vec2 {
    if ui.ctx().wants_keyboard_input() {
        return Vec2::ZERO;
    }
    let mut dir = Vec2::ZERO;
    ui.input(|i| {
        if i.key_down(egui::Key::W) || i.key_down(egui::Key::ArrowUp) {
            dir.y += 1.0;
        }
        if i.key_down(egui::Key::S) || i.key_down(egui::Key::ArrowDown) {
            dir.y -= 1.0;
        }
        if i.key_down(egui::Key::A) || i.key_down(egui::Key::ArrowLeft) {
            dir.x -= 1.0;
        }
        if i.key_down(egui::Key::D) || i.key_down(egui::Key::ArrowRight) {
            dir.x += 1.0;
        }
    });
    if dir.length_sq() <= 0.0 {
        return Vec2::ZERO;
    }
    let norm = dir.normalized();
    let speed = (distance * 0.85).max(30.0);
    let forward = Vec2::new(-yaw.sin(), -yaw.cos());
    let right = Vec2::new(yaw.cos(), -yaw.sin());
    (forward * norm.y + right * norm.x) * speed * dt
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[derive(Clone, Copy)]
pub struct OrbitCamera {
    pub view_center: Pos2,
    pub focal: f32,
    pub cam_pos: [f32; 3],
    pub right: [f32; 3],
    pub up: [f32; 3],
    pub forward: [f32; 3],
    pub cam_dir: [f32; 3],
    pub yaw: f32,
    pub distance: f32,
}

pub fn fit_distance(layout_w: f32, layout_h: f32, viewport: Rect) -> f32 {
    let focal = viewport.height().max(1.0) * 0.9;
    let extent = ((layout_w * layout_w + layout_h * layout_h).sqrt() * 0.5).max(32.0);
    let radius_px = (viewport.width().min(viewport.height()) * 0.42).max(1.0);
    (extent * focal / radius_px).clamp(60.0, 50_000.0)
}

impl OrbitCamera {
    pub fn new(viewport: Rect, yaw: f32, pitch: f32, distance: f32, target: Vec2) -> Self {
        let cy = yaw.cos();
        let sy = yaw.sin();
        let cp = pitch.cos();
        let sp = pitch.sin();
        let cam_dir = [sy * cp, sp, cy * cp];
        let cam_pos = [
            target.x + cam_dir[0] * distance,
            cam_dir[1] * distance,
            target.y + cam_dir[2] * distance,
        ];
        let forward = [-cam_dir[0], -cam_dir[1], -cam_dir[2]];
        let right = [cy, 0.0, -sy];
        let up = cross(right, forward);
        let focal = viewport.height().max(1.0) * 0.9;
        Self {
            view_center: viewport.center(),
            focal,
            cam_pos,
            right,
            up,
            forward,
            cam_dir,
            yaw,
            distance,
        }
    }

    pub fn project(&self, x: f32, y: f32, z: f32) -> Option<(Pos2, f32)> {
        let px = x - self.cam_pos[0];
        let py = y - self.cam_pos[1];
        let pz = z - self.cam_pos[2];
        let depth = px * self.forward[0] + py * self.forward[1] + pz * self.forward[2];
        if depth <= 1.0 {
            return None;
        }
        let cx = px * self.right[0] + py * self.right[1] + pz * self.right[2];
        let cy = px * self.up[0] + py * self.up[1] + pz * self.up[2];
        let scale = self.focal / depth;
        Some((
            Pos2::new(
                self.view_center.x + cx * scale,
                self.view_center.y - cy * scale,
            ),
            depth,
        ))
    }

    pub fn distance_to(&self, x: f32, y: f32, z: f32) -> f32 {
        let dx = x - self.cam_pos[0];
        let dy = y - self.cam_pos[1];
        let dz = z - self.cam_pos[2];
        (dx * dx + dy * dy + dz * dz).sqrt()
    }

    pub fn visible_face(&self, nx: f32, nz: f32) -> bool {
        nx * self.cam_dir[0] + nz * self.cam_dir[2] > 0.0
    }

    pub fn ground_point(&self, screen: Pos2) -> Option<Vec2> {
        let ndc_x = (screen.x - self.view_center.x) / self.focal;
        let ndc_y = -(screen.y - self.view_center.y) / self.focal;
        let mut dir = [0.0f32; 3];
        for i in 0..3 {
            dir[i] = self.forward[i] + self.right[i] * ndc_x + self.up[i] * ndc_y;
        }
        let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
        if len <= 1e-6 {
            return None;
        }
        dir[0] /= len;
        dir[1] /= len;
        dir[2] /= len;
        if dir[1].abs() < 1e-4 {
            return None;
        }
        let t = -self.cam_pos[1] / dir[1];
        if t <= 0.0 {
            return None;
        }
        Some(Vec2::new(
            self.cam_pos[0] + dir[0] * t,
            self.cam_pos[2] + dir[2] * t,
        ))
    }

    pub fn pan_delta(&self, delta: Vec2) -> Vec2 {
        let scale = self.distance / self.focal;
        let cy = self.yaw.cos();
        let sy = self.yaw.sin();
        let right_x = cy;
        let right_z = -sy;
        let fwd_x = -sy;
        let fwd_z = -cy;
        Vec2::new(
            (-right_x * delta.x + fwd_x * delta.y) * scale,
            (-right_z * delta.x + fwd_z * delta.y) * scale,
        )
    }
}
