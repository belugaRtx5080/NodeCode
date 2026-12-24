use crate::ffi::FileNode;

pub const WORLD_W: f32 = 4096.0;
pub const WORLD_H: f32 = 2560.0;
const MIN_ZOOM: f32 = 1.0;
const MAX_ZOOM: f32 = 128.0;

#[derive(Clone, Copy)]
pub struct Camera {
    pub zoom: f32,
    pub cx: f32,
    pub cy: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            zoom: MIN_ZOOM,
            cx: WORLD_W * 0.5,
            cy: WORLD_H * 0.5,
        }
    }
}

impl Camera {
    pub fn view_rect(&self) -> (f32, f32, f32, f32) {
        let vw = WORLD_W / self.zoom.max(MIN_ZOOM);
        let vh = WORLD_H / self.zoom.max(MIN_ZOOM);
        (self.cx - vw * 0.5, self.cy - vh * 0.5, vw, vh)
    }

    pub fn clamp_center(&mut self) {
        let vw = WORLD_W / self.zoom.max(MIN_ZOOM);
        let vh = WORLD_H / self.zoom.max(MIN_ZOOM);
        let half_w = vw * 0.5;
        let half_h = vh * 0.5;
        if vw >= WORLD_W {
            self.cx = WORLD_W * 0.5;
        } else {
            self.cx = self.cx.clamp(half_w, WORLD_W - half_w);
        }
        if vh >= WORLD_H {
            self.cy = WORLD_H * 0.5;
        } else {
            self.cy = self.cy.clamp(half_h, WORLD_H - half_h);
        }
    }

    pub fn zoom_by(&mut self, factor: f32) {
        self.zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        self.clamp_center();
    }

    pub fn pan(&mut self, dx: f32, dy: f32) {
        let (_, _, vw, vh) = self.view_rect();
        self.cx += dx * vw * 0.14;
        self.cy += dy * vh * 0.14;
        self.clamp_center();
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn focus_node(&mut self, node: &FileNode) {
        if node.w <= 0.0 || node.h <= 0.0 {
            return;
        }
        let zoom_x = WORLD_W / ((node.w / 0.82).max(1.0));
        let zoom_y = WORLD_H / ((node.h / 0.82).max(1.0));
        self.zoom = zoom_x.min(zoom_y).clamp(MIN_ZOOM, MAX_ZOOM);
        self.cx = node.x + node.w * 0.5;
        self.cy = node.y + node.h * 0.5;
        self.clamp_center();
    }
}
