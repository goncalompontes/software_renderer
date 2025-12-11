use glam::{Mat4, Vec2, Vec3A};
use image::{ImageBuffer, RgbaImage};
use renderer::mesh::loader::MeshLoader;
use renderer::mesh::obj::ObjLoader;
use renderer::render::InputVertex;
use renderer::{
    Color, Context, InstanceAttributes, Interpolable, OutputVertex, Pipeline, Sampler, StdVertex,
    Triplet, Uniform, World,
};
use std::sync::Arc;

pub struct ExamplePipeline;

#[derive(Copy, Clone)]
pub struct ExampleAttributes {
    view_position: Vec3A,
    view_normal: Vec3A,
    view_direction: Vec3A,
    light_direction: Vec3A,
}

impl Interpolable for ExampleAttributes {
    type Result = ExampleAttributes;

    fn interpolate(values: Triplet<&Self>, _weights: Vec3A) -> Self::Result {
        ExampleAttributes {
            view_position: Vec3A::interpolate(
                (
                    &values.0.view_position,
                    &values.1.view_position,
                    &values.2.view_position,
                ),
                Vec3A::splat(1.0 / 3.0),
            ),
            view_normal: Vec3A::interpolate(
                (
                    &values.0.view_normal,
                    &values.1.view_normal,
                    &values.2.view_normal,
                ),
                Vec3A::splat(1.0 / 3.0),
            ),
            view_direction: Vec3A::interpolate(
                (
                    &values.0.view_direction,
                    &values.1.view_direction,
                    &values.2.view_direction,
                ),
                Vec3A::splat(1.0 / 3.0),
            ),
            light_direction: Vec3A::interpolate(
                (
                    &values.0.light_direction,
                    &values.1.light_direction,
                    &values.2.light_direction,
                ),
                Vec3A::splat(1.0 / 3.0),
            ),
        }
    }
}

impl Pipeline for ExamplePipeline {
    type Vertex = StdVertex;
    type Attrs = ExampleAttributes;

    fn vertex<'a>(
        &'a self,
        ctx: &'a Context,
        vertex: InputVertex<'a, Self::Vertex>,
    ) -> OutputVertex<Self::Attrs> {
        let camera = ctx.uniform::<CameraUniform>();
        let light = ctx.uniform::<LightUniform>();

        let model = vertex.instance.transform;
        let view = camera.view();
        let projection = camera.perspective(ctx.dimensions);
        let model_view = view * model;
        let model_view_projection = projection * model_view;

        let view_position = model_view.transform_point3a(vertex.data.position);

        let normal = vertex.data.normal;
        let view_normal = model_view.inverse().transpose().transform_vector3a(normal);

        // Use project_point3 for proper perspective division
        // This performs the division by w after the matrix multiplication
        let clip_position = model_view_projection.project_point3a(vertex.data.position);

        let light_direction = (view_position - light.position).normalize();
        let view_direction = (view_position - camera.from).normalize();

        let attributes = ExampleAttributes {
            view_position,
            view_normal,
            view_direction,
            light_direction,
        };

        OutputVertex { position: clip_position, attributes }
    }

    fn fragment<'a>(
        &'a self,
        ctx: &'a Context,
        interpolated: <OutputVertex<Self::Attrs> as Interpolable>::Result,
    ) -> Color {
        let diffuse_color = Color::GRAY;
        let shininess = 32.0;
        let specular = Color::WHITE;

        let light = ctx.uniform::<LightUniform>();

        let normal = interpolated.attributes.view_normal;


        let reflected = (2.0 * normal.dot(interpolated.attributes.light_direction) * normal
            - interpolated.attributes.light_direction)
            .normalize();

        let diffuse_factor = interpolated.attributes.light_direction.dot(normal).max(0.0);
        let specular_factor = reflected
            .dot(interpolated.attributes.view_direction)
            .max(0.0)
            .powf(shininess);

        let ambient = Color::BLACK;
        let diffuse = diffuse_color * diffuse_factor * light.color;
        let specular = specular * specular_factor * light.color;

        (ambient + diffuse + specular).with_alpha(diffuse_color.a)
    }
}

pub struct LightUniform {
    pub position: Vec3A,
    pub color: Color,
}
impl Uniform for LightUniform {}

impl LightUniform {
    pub fn new(position: impl Into<Vec3A>, color: impl Into<Color>) -> Self {
        Self {
            position: position.into(),
            color: color.into(),
        }
    }
}

#[derive(Copy, Clone)]
pub struct CameraUniform {
    from: Vec3A,
    to: Vec3A,
    up: Vec3A,
    fov: f32,
    near: f32,
    far: f32,
}
impl Uniform for CameraUniform {}

impl CameraUniform {
    pub fn new(from: impl Into<Vec3A>, to: impl Into<Vec3A>) -> Self {
        Self::with_up(from, to, Vec3A::Y)
    }

    pub fn with_up(from: impl Into<Vec3A>, to: impl Into<Vec3A>, up: impl Into<Vec3A>) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            up: up.into(),
            fov: std::f32::consts::FRAC_PI_4,
            near: 0.1,
            far: 100.0,
        }
    }

    pub(crate) fn aspect_ratio(dimensions: Vec2) -> f32 {
        let Vec2 {
            x: width,
            y: height,
        } = dimensions;
        width / height
    }

    pub(crate) fn view(&self) -> Mat4 {
        Mat4::look_at_lh(self.from.into(), self.to.into(), self.up.into())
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

pub struct Skybox;

impl Sampler for Skybox {
    fn sample(&self, _uv: Vec2) -> Color {
        Color::WHITE
    }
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

fn main() {
    let dimensions = Vec2::new(1920.0, 1080.0);
    let camera = CameraUniform::new(Vec3A::splat(1.5), Vec3A::ZERO);
    let light = LightUniform::new(Vec3A::splat(10.0), Color::WHITE);
    let skybox = Skybox;
    let pipeline = Arc::new(ExamplePipeline);

    let mesh_group = ObjLoader::load("crates/app/assets/diablo3_pose.obj")
        .expect("Failed to load OBJ")
        .try_as_std()
        .expect("Failed to convert to standard mesh");

    let eyes_mesh = mesh_group.iter().next().unwrap().1.clone();

    let attributes = vec![InstanceAttributes::default(); 10];

    let world = World::new(dimensions)
        .with_uniform_immut(camera)
        .with_uniform_immut(light)
        .with_sampler(skybox)
        .with_pipeline(pipeline)
        .with_mesh_instances::<ExamplePipeline>(eyes_mesh, |world, handle| {
            attributes.iter().for_each(|attr| {
                let _ = world.insert_instance(handle.clone(), *attr);
            });
        })
        .unwrap_or_else(|_| panic!("Failed to create world"));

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
