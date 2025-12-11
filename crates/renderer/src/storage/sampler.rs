use glam::Vec2;
use crate::Color;

pub trait Sampler: 'static {
    fn sample(&self, uv: Vec2) -> Color;
}