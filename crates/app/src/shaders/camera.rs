use glam::{Mat4, Vec2, Vec3};

pub struct Camera {
    from: Vec3,
    to: Vec3,
    up: Vec3,
    fov: f32,
    near: f32,
    far: f32,
}

impl Camera {
    pub fn new(from: Vec3, to: Vec3, up: Vec3) -> Self {
        Self {
            from,
            to,
            up,
            fov: std::f32::consts::FRAC_PI_4,
            near: 0.1,
            far: 100.0,
        }
    }

    pub fn position(&self) -> Vec3 {
        self.from
    }

    pub(crate) fn aspect_ratio(dimensions: Vec2) -> f32 {
        let Vec2 { x: width, y: height } = dimensions;
        width / height
    }

    pub(crate) fn view(&self) -> Mat4 {
        Mat4::look_at_lh(self.from, self.to, self.up)
    }

    pub(crate) fn perspective(&self, dimensions: Vec2) -> Mat4 {
        Mat4::perspective_lh(
            self.fov,
            Self::aspect_ratio(dimensions),
            self.near,
            self.far,
        )
    }
}