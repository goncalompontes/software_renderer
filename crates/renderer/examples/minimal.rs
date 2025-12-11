use glam::{Vec2, Vec3A, Vec3Swizzles};
use image::{ImageBuffer, RgbaImage};
use renderer::mesh::MeshBuilder;
use renderer::render::InputVertex;
use renderer::{Color, Context, InstanceAttributes, Interpolable, Mesh, OutputVertex, Pipeline, StdVertex, World};
use std::sync::Arc;

struct PipelineImpl;
impl Pipeline for PipelineImpl {
    type Vertex = StdVertex;
    type Attrs = ();

    fn vertex<'a>(
        &'a self,
        ctx: &'a Context,
        vertex: InputVertex<'a, Self::Vertex>,
    ) -> OutputVertex<Self::Attrs> {
        let position = match vertex.index {
            0 => Vec3A::new(0.0, 0.5, 0.0),      // Top - Red
            1 => Vec3A::new(-0.5, -0.5, 0.0),    // Bottom left - Green
            2 => Vec3A::new(0.5, -0.5, 0.0),     // Bottom right - Blue
            _ => Vec3A::ZERO,
        };

        OutputVertex {
            position,
            attributes: ()
        }
    }

    fn fragment<'a>(
        &'a self,
        ctx: &'a Context,
        interpolated: <OutputVertex<Self::Attrs> as Interpolable>::Result,
    ) -> Color {
        let color = interpolated.position.xzy().map(|c| c * 0.5 + 0.5).into();
        color
    }
}

fn main() {
    let dimensions = Vec2::new(1920.0, 1080.0);
    let vertices = vec![
        StdVertex {
            position: Vec3A::new(0.0, 0.5, 0.0),      // Top - Red
            normal: Vec3A::Z,
            uv: Vec2::ZERO,
        },
        StdVertex {
            position: Vec3A::new(-0.5, -0.5, 0.0),    // Bottom left - Green
            normal: Vec3A::Z,
            uv: Vec2::ZERO,
        },
        StdVertex {
            position: Vec3A::new(0.5, -0.5, 0.0),     // Bottom right - Blue
            normal: Vec3A::Z,
            uv: Vec2::ZERO,
        },
    ];

    let indices = vec![0, 2, 1];
    let mesh = Arc::new(Mesh {
        vertices,
        indices,
    });
    let pipeline = Arc::new(PipelineImpl);
    let world = World::new(dimensions)
        .with_pipeline(pipeline)
        .with_mesh_instances::<PipelineImpl>(mesh, |world, handle| {
            let _instance_handle = world.insert_instance(
                handle,
                InstanceAttributes {
                    transform: Default::default(),
                },
            );
        })
        .unwrap_or_else(|world| world);
    world.render();
    let color_buffer = world.get_color_buffer_rgba();
    save_rgba_vec_to_png(
        color_buffer,
        dimensions.x as u32,
        dimensions.y as u32,
        "output.png",
    )
    .unwrap();
}

pub fn save_rgba_vec_to_png(
    buffer: Vec<u8>,
    width: u32,
    height: u32,
    path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let img: RgbaImage =
        ImageBuffer::from_raw(width, height, buffer).ok_or("Invalid buffer size or dimensions")?;

    img.save(path)?;
    Ok(())
}
