use egui::Pos2;

#[derive(Clone, Copy)]
pub struct OrbitCamera {
    pub center_x: f32,
    pub center_y: f32,
    pub view_center: Pos2,
    pub distance: f32,
    pub focal: f32,
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
    cam_dir: [f32; 3],
}

impl OrbitCamera {
    pub fn new(
        layout_w: f32,
        layout_h: f32,
        view_center: Pos2,
        yaw: f32,
        pitch: f32,
        zoom: f32,
    ) -> Self {
        let cy = yaw.cos();
        let sy = yaw.sin();
        let cp = pitch.cos();
        let sp = pitch.sin();
        let cam_dir = [sy * cp, -cy * cp, sp];
        let forward = [-sy * cp, cy * cp, -sp];
        let right = [cy, sy, 0.0];
        let up = [-sy * sp, cy * sp, cp];
        let extent = layout_w.max(layout_h).max(64.0);
        let distance = extent * 1.35;
        let focal = distance * zoom.max(0.01) * 0.72;
        Self {
            center_x: layout_w * 0.5,
            center_y: layout_h * 0.5,
            view_center,
            distance,
            focal,
            right,
            up,
            forward,
            cam_dir,
        }
    }

    pub fn project(&self, x: f32, y: f32, z: f32) -> Option<(Pos2, f32)> {
        let dx = x - self.center_x;
        let dy = y - self.center_y;
        let dz = z;
        let rc = dx * self.right[0] + dy * self.right[1] + dz * self.right[2];
        let uc = dx * self.up[0] + dy * self.up[1] + dz * self.up[2];
        let fc = dx * self.forward[0] + dy * self.forward[1] + dz * self.forward[2];
        let depth = self.distance + fc;
        if depth <= 1.0 {
            return None;
        }
        let scale = self.focal / depth;
        Some((
            Pos2::new(
                self.view_center.x + rc * scale,
                self.view_center.y - uc * scale,
            ),
            depth,
        ))
    }

    pub fn visible_side(&self, nx: f32, ny: f32) -> bool {
        nx * self.cam_dir[0] + ny * self.cam_dir[1] > 0.0
    }
}
