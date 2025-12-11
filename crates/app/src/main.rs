mod shaders;

use std::fmt::{Debug, Display};
use std::ops::{Add, Deref, DerefMut};
use crate::shaders::{Light, PhongMaterial, PhongShader, ProjectionShader};
use eframe::egui::load::SizedTexture;
use eframe::egui::{
    CentralPanel, Context, ImageSource, TextureHandle, TextureOptions, ViewportBuilder,
};
use eframe::emath::Vec2;
use eframe::Frame;
use glam::Vec3;
use renderer::color::Color;
use renderer::scene::Texture;
use renderer::Transform;
use renderer::{
    Dimensions, FragmentShader, InstanceAttributes, InstanceId, Interpolable, Scene, VertexShader,
};
use shaders::camera::Camera;
use std::path::PathBuf;
use std::sync::Arc;

struct MainApp {
    instances: Vec<InstanceId>,
    scene: Scene,
    texture: Option<TextureHandle>,
    ctx: Option<renderer::Context>,
}

impl MainApp {
    pub fn new(instance: Vec<InstanceId>, scene: Scene, ctx: renderer::Context) -> Self {
        Self {
            instances: instance,
            scene,
            texture: None,
            ctx: Some(ctx),
        }
    }
}

impl MainApp {
    pub fn update_texture(&mut self, ctx: &Context, size: Vec2) {
        let scale = 1.0;
        let dimensions = Dimensions {
            width: (size.x / scale) as u32,
            height: (size.y / scale) as u32,
        };
        let mut prev_ctx = self.ctx.take().unwrap();
        prev_ctx.set_dimensions(dimensions);
        let new_ctx = self.scene.render(prev_ctx);
        let color_image = new_ctx.color_image();
        match &mut self.texture {
            None => {
                self.texture =
                    Some(ctx.load_texture("test-image", color_image, TextureOptions::NEAREST));
            }
            Some(texture) => {
                texture.set(color_image, TextureOptions::NEAREST);
            }
        }

        self.ctx = Some(new_ctx);
    }
}

impl eframe::App for MainApp {
    fn update(&mut self, ctx: &Context, frame: &mut Frame) {
        let dt = ctx.input(|state| state.unstable_dt);

        self.instances.iter().for_each(|&instance| {
            let mut instance = self.scene.instance_mut(instance).unwrap();

            let material_id = instance.material_id();

            instance.attributes.transform.rotate_y_degrees(45.0 * dt);

            let material = self.scene.material_mut(material_id).unwrap();
            //material
        });

        CentralPanel::default().show(ctx, |ui| {
            let size = ui.available_size();
            self.update_texture(ctx, size);
            let texture = self.texture.as_ref().unwrap();
            ui.image(ImageSource::Texture(SizedTexture::new(
                texture,
                ui.available_size(),
            )));
        });

        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
}

fn init_render() {
    let mut scene = Scene::new();
    let camera = Camera::new(Vec3::new(0.0, 0.5, 3.0), Vec3::new(0.0, 0.0, 0.0), Vec3::Y);
    let light = Light::new(Vec3::new(10.0, 5.0, 5.0), Color::rgb_const(1.0, 1.0, 0.8));
    let vertex_shader = Arc::new(ProjectionShader::new(camera, &light));
    let directory = PathBuf::from("crates/app/assets/obj/african_head/");
    let head_texture = Arc::new(
        Texture::new(
            directory.join("african_head_nm.tga"),
            directory.join("african_head_diffuse.tga"),
        )
        .unwrap(),
    );
    let eye_inner_texture = Arc::new(
        Texture::new(
            directory.join("african_head_eye_inner_nm.tga"),
            directory.join("african_head_eye_inner_diffuse.tga"),
        )
        .unwrap(),
    );
    let eye_outer_texture = Arc::new(
        Texture::new(
            directory.join("african_head_eye_outer_nm.tga"),
            directory.join("african_head_eye_outer_diffuse.tga"),
        )
        .unwrap(),
    );
    //let phong_material = PhongMaterial::new(
    //    Color::DARK_GRAY * 0.2,
    //    Color::ORANGE,
    //    Color::RED,
    //    30.0,
    //);
    let phong_material =
        PhongMaterial::new(Color::LIGHT_YELLOW, Color::WHITE, Color::WHITE * 0.5, 40.0);
    let fragment_shader = Arc::new(PhongShader::new(&light, phong_material));
    let material = scene.new_material(
        vertex_shader.clone(),
        fragment_shader.clone(),
        Option::<()>::None,
    );
    let head_meshes = scene
        .load_obj_mesh("crates/app/assets/obj/african_head/african_head.obj")
        .unwrap();

    let eye_inner_meshes = scene
        .load_obj_mesh("crates/app/assets/obj/african_head/african_head_eye_inner.obj")
        .unwrap();

    let eye_outer_meshes = scene
        .load_obj_mesh("crates/app/assets/obj/african_head/african_head_eye_outer.obj")
        .unwrap();

    let head_instances: Vec<_> = head_meshes
        .iter()
        .map(|&mesh_id| {
            scene.new_instance(
                mesh_id,
                material,
                InstanceAttributes::new(
                    Transform::default().with_scale(1.0),
                    Some(head_texture.clone()),
                ),
            )
        })
        .collect();

    let eye_inner_instances: Vec<_> = eye_inner_meshes
        .iter()
        .map(|&mesh_id| {
            scene.new_instance(
                mesh_id,
                material,
                InstanceAttributes::new(
                    Transform::default().with_scale(1.0),
                    Some(eye_inner_texture.clone()),
                ),
            )
        })
        .collect();

    let eye_outer_instances: Vec<_> = eye_outer_meshes
        .iter()
        .map(|&mesh_id| {
            scene.new_instance(
                mesh_id,
                material,
                InstanceAttributes::new(
                    Transform::default().with_scale(1.0),
                    Some(eye_outer_texture.clone()),
                ),
            )
        })
        .collect();

    let instances = head_instances
        .iter()
        .chain(eye_inner_instances.iter())
        .chain(eye_outer_instances.iter())
        .cloned()
        .collect();

    let dimensions = Dimensions::new(1920, 1080);
    let app = MainApp::new(instances, scene, renderer::Context::new(dimensions));

    let native_options = eframe::NativeOptions {
        viewport: ViewportBuilder::default().with_title("Software Renderer with Editor"),
        ..Default::default()
    };

    eframe::run_native(
        "Software renderer",
        native_options,
        Box::new(|_cc| Ok(Box::new(app))),
    )
    .expect("Failed to run application");
}

fn main() {
    init_render();
}