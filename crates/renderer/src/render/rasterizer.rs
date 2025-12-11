use glam::{Vec2, Vec3A};
use crate::Triplet;

pub struct Rasterizer;

impl Rasterizer {
    pub fn clip_to_screen(clip_position: Vec3A, dimensions: Vec2) -> Option<Vec3A> {
        let range = -1.0..1.0;

        if !range.contains(&clip_position.x)
            || !range.contains(&clip_position.y)
            || !range.contains(&clip_position.z)
        {
            return None;
        }

        let x = (clip_position.x + 1.0) * 0.5 * dimensions.x;
        let y = (1.0 - clip_position.y) * 0.5 * dimensions.y;
        let z = (clip_position.z + 1.0) * 0.5;

        Some(Vec3A::new(x, y, z))
    }

    pub fn triangle_to_screen(triplet: Triplet<Vec3A>, dimensions: Vec2) -> Option<Triplet<Vec3A>> {
        let a = Self::clip_to_screen(triplet.0, dimensions)?;
        let b = Self::clip_to_screen(triplet.1, dimensions)?;
        let c = Self::clip_to_screen(triplet.2, dimensions)?;
        Some((a, b, c))
    }

    pub fn triangle_bounding_box(triplet: Triplet<Vec3A>) -> (Vec2, Vec2) {
        let min_x = triplet.0.x.min(triplet.1.x).min(triplet.2.x);
        let max_x = triplet.0.x.max(triplet.1.x).max(triplet.2.x);
        let min_y = triplet.0.y.min(triplet.1.y).min(triplet.2.y);
        let max_y = triplet.0.y.max(triplet.1.y).max(triplet.2.y);
        (Vec2::new(min_x, min_y), Vec2::new(max_x, max_y))
    }

    pub fn signed_triangle_area(triplet: Triplet<Vec3A>) -> f32 {
        0.5 * ((triplet.1.x - triplet.0.x) * (triplet.2.y - triplet.0.y)
            - (triplet.2.x - triplet.0.x) * (triplet.1.y - triplet.0.y))
    }

    pub fn barycentric_weights(point: Vec2, triplet: Triplet<Vec3A>) -> Vec3A {
        let point = Vec3A::new(point.x, point.y, 0.0);
        let alpha = Self::signed_triangle_area((point, triplet.1, triplet.2));
        let beta = Self::signed_triangle_area((point, triplet.2, triplet.0));
        let gamma = Self::signed_triangle_area((point, triplet.0, triplet.1));
        Vec3A::new(alpha, beta, gamma)
    }
}