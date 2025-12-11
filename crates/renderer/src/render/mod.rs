pub mod interpolation;
pub mod rasterizer;

pub use interpolation::Interpolable;
pub use rasterizer::Rasterizer;
use glam::{Mat4, Vec3, Vec3A};
use crate::InstanceAttributes;
use crate::render::interpolation::Triplet;

pub struct InputVertex<'a, V> {
    pub instance: &'a InstanceAttributes,
    pub index: usize,
    pub data: &'a V,
}

pub struct OutputVertex<T> {
    pub position: Vec3A,
    pub attributes: T,
}

impl<T: Interpolable> Interpolable for OutputVertex<T> {
    type Result = OutputVertex<T::Result>;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        OutputVertex {
            position: Vec3A::interpolate((&values.0.position, &values.1.position, &values.2.position), weights),
            attributes: T::interpolate((&values.0.attributes, &values.1.attributes, &values.2.attributes), weights),
        }
    }
}