use crate::shaders::camera::Camera;
use glam::{Mat4, Vec2, Vec3};
use renderer::scene::Texture;
use renderer::Color;
use renderer::{FragmentShader, PublicContext, VertexData, VertexInput, VertexShader};
use renderer_derive::{Interpolate, Normalize};
use std::sync::Arc;

pub struct PhongMaterial {
    pub ambient: Color,
    pub diffuse: Color,
    pub specular: Color,
    pub shininess: f32,
}

impl PhongMaterial {
    pub fn new(ambient: Color, diffuse: Color, specular: Color, shininess: f32) -> Self {
        Self {
            ambient,
            diffuse,
            specular,
            shininess,
        }
    }

    pub fn emerald() -> Self {
        Self {
            ambient: Color::rgb(0.0215, 0.1745, 0.0215),
            diffuse: Color::rgb(0.07568, 0.61424, 0.07568),
            specular: Color::rgb(0.633, 0.727811, 0.633),
            shininess: 76.8,
        }
    }

    pub fn gold() -> Self {
        Self {
            ambient: Color::rgb(0.24725, 0.1995, 0.0745),
            diffuse: Color::rgb(0.75164, 0.60648, 0.22648),
            specular: Color::rgb(0.628281, 0.555802, 0.366065),
            shininess: 51.2,
        }
    }

    pub fn ruby() -> Self {
        Self {
            ambient: Color::rgb(0.1745, 0.01175, 0.01175),
            diffuse: Color::rgb(0.61424, 0.04136, 0.04136),
            specular: Color::rgb(0.727811, 0.626959, 0.626959),
            shininess: 76.8,
        }
    }

    pub fn plastic(color: Color) -> Self {
        Self {
            ambient: color * 0.1,
            diffuse: color * 0.6,
            specular: Color::WHITE,
            shininess: 32.0,
        }
    }

    pub fn metal(color: Color) -> Self {
        Self {
            ambient: color * 0.1,
            diffuse: color * 0.4,
            specular: color,
            shininess: 64.0,
        }
    }
}

pub struct Light {
    pub position: Vec3,
    pub color: Color,
}

impl Light {
    pub fn new(position: Vec3, color: Color) -> Self {
        Self { position, color }
    }
}

#[derive(Clone, Interpolate)]
pub struct TextureAttributes {
    #[skip_interpolation]
    pub texture: Arc<Texture>,
    pub uv: Vec2,
    #[skip_interpolation]
    pub model_view: Mat4,
}

#[derive(Clone, Interpolate)]
pub struct Attributes {
    position: Vec3,
    #[normalize_interpolation]
    normal: Option<Vec3>,

    #[normalize_interpolation]
    view_direction: Vec3,
    #[normalize_interpolation]
    light_direction: Vec3,

    texture_attrs: Option<TextureAttributes>,
}

pub struct ProjectionShader {
    camera: Camera,
    light_position: Vec3,
}

impl ProjectionShader {
    pub fn new(camera: Camera, light: &Light) -> Self {
        Self {
            camera,
            light_position: light.position,
        }
    }
}

impl VertexShader for ProjectionShader {
    type Attrs = Attributes;

    fn vertex(
        &self,
        public_context: &PublicContext,
        input: VertexInput,
    ) -> Option<VertexData<Self::Attrs>> {
        //println!("Vertex shader called");
        let model = *input.model;
        let view = self.camera.view();
        let projection = self.camera.perspective(public_context.dimensions);

        let model_view = view * model;
        let model_view_projection = projection * model_view;

        let view_position = model_view.transform_point3(*input.position);

        let view_normal = input
            .normal
            .map(|normal| model_view.inverse().transpose().transform_vector3(*normal));

        // Use project_point3 for proper perspective division
        // This performs the division by w after the matrix multiplication
        let clip_position = model_view_projection.project_point3(*input.position);

        let light_direction = (view_position - self.light_position).normalize();
        let view_direction = (view_position - self.camera.position()).normalize();

        let texture_attrs = input.texture.and_then(|texture| {
            let model_view = model_view.inverse().transpose();
            input.uv.map(|&uv| TextureAttributes {
                texture,
                uv,
                model_view,
            })
        });

        let attributes = Attributes {
            position: view_position,
            normal: view_normal,
            view_direction,
            light_direction,
            texture_attrs
        };

        Some(VertexData::new(clip_position, attributes))
    }
}

pub struct PhongShader {
    light_color: Color,
    material: PhongMaterial,
}

impl PhongShader {
    pub fn new(light: &Light, material: PhongMaterial) -> Self {
        Self {
            light_color: light.color,
            material,
        }
    }
}

impl FragmentShader for PhongShader {
    type Attrs = Attributes;

    fn gouraud_enabled(&self) -> bool {
        false
    }

    fn fragment(&self, _ctx: &PublicContext, data: VertexData<Self::Attrs>) -> Option<Color> {
        let normal = data.attributes.texture_attrs.as_ref().map(|attrs| {
            let normal = attrs.texture.sample_normal(attrs.uv);
           attrs.model_view.transform_vector3(normal)
        }).or(data.attributes.normal)?;

        let diffuse_color = data.attributes.texture_attrs.as_ref().map(|attrs| {
            attrs.texture.sample_diffuse(attrs.uv)
        }).unwrap_or(self.material.diffuse);

        let reflected = (2.0 * normal.dot(data.attributes.light_direction) * normal
            - data.attributes.light_direction)
            .normalize();

        let diffuse_factor = data.attributes.light_direction.dot(normal).max(0.0);
        let specular_factor = reflected
            .dot(data.attributes.view_direction)
            .max(0.0)
            .powf(self.material.shininess);

        let ambient = Color::BLACK;
        let diffuse = diffuse_color * diffuse_factor * self.light_color;
        let specular = self.material.specular * specular_factor * self.light_color;

        let color = (ambient + diffuse + specular).with_alpha(diffuse_color.a);
        Some(color)
    }
}
