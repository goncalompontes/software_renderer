use crate::{Context, Triplet, OutputVertex, Interpolable, Color};
use crate::mesh::Mesh;
use crate::instance::InstanceGroup;
use crate::render::rasterizer::Rasterizer;
use glam::{Vec2, Vec3A};
use itertools::Itertools;
use crate::render::InputVertex;

pub trait Pipeline: 'static {
    type Vertex;
    type Attrs: Interpolable;

    fn vertex<'a>(
        &'a self,
        ctx: &'a Context,
        vertex: InputVertex<'a, Self::Vertex>,
    ) -> OutputVertex<Self::Attrs>;

    fn fragment<'a>(
        &'a self,
        ctx: &'a Context,
        interpolated: <OutputVertex<Self::Attrs> as Interpolable>::Result,
    ) -> Color;

    fn render(&self, ctx: &Context, group: &InstanceGroup<Self>) {
        let mesh = &group.mesh;

        group.instances.iter().for_each(|(_, attributes)| {
            mesh.indices
                .iter()
                .map(|index| {
                    let instance_vertex = InputVertex {
                        instance: attributes,
                        index: *index,
                        data: &mesh.vertices[*index],
                    };
                    self.vertex(ctx, instance_vertex)
                })
                .tuples::<Triplet<OutputVertex<Self::Attrs>>>()
                .for_each(|triplet| {
                    let positions = (triplet.0.position, triplet.1.position, triplet.2.position);
                    let screen = match Rasterizer::triangle_to_screen(positions, ctx.dimensions) {
                        None => return,
                        Some(t) => t,
                    };

                    let (min, max) = Rasterizer::triangle_bounding_box(screen);
                    let total_area = Rasterizer::signed_triangle_area(screen);
                    let Vec2 {
                        x: width,
                        y: height,
                    } = ctx.dimensions;

                    if total_area <= 0.0 {
                        return;
                    }


                    let inv_total_area = 1.0 / total_area;
                    let min_x = min.x.max(0.0) as usize;
                    let min_y = min.y.max(0.0) as usize;
                    let max_x = max.x.min(width - 1.0) as usize;
                    let max_y = max.y.min(height - 1.0) as usize;

                    (min_x..=max_x).for_each(|x| {
                        (min_y..=max_y).for_each(|y| {
                            let point = Vec2::new(x as f32, y as f32);
                            let weights = Rasterizer::barycentric_weights(point, screen) * inv_total_area;

                            if weights.x < 0.0 || weights.y < 0.0 || weights.z < 0.0 {
                                return;
                            }

                            let triangle = (&triplet.0, &triplet.1, &triplet.2);
                            let fragment = OutputVertex::<Self::Attrs>::interpolate(triangle, weights);
                            let z = fragment.position.z;

                            let current_depth = ctx.read_depth(x, y);
                            if z < current_depth {
                                let color = self.fragment(ctx, fragment);
                                ctx.test_and_apply_depth(x, y, z, color);
                            }
                        })
                    })
                })
        })
    }
}