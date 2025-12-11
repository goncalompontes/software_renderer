use glam::{Vec2, Vec3A as Vec3};
use crate::Color;

pub struct StdVertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
}

pub trait TryIntoStdVertex: Sized {
    fn try_into_std_vertex(triangle: crate::Triplet<Self>) -> Result<crate::Triplet<StdVertex>, ()>;
}