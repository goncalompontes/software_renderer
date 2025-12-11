use glam::Vec2;
use std::sync::Arc;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use slotmap::SlotMap;
use specialized_map::{anymap, specialized_map};
use specialized_map::anymap::any::{IntoBox, UncheckedAnyExt};

use crate::Context;
use crate::pipeline::Pipeline;
use crate::mesh::{Mesh, MeshHandle, MeshKey};
use crate::instance::{InstanceGroup, InstanceHandle, InstanceAttributes};
use crate::storage::{Uniform, UniformEntry, Sampler};

#[derive(Copy, Clone)]
pub struct HandlePair<P: Pipeline> {
    pub mesh: MeshHandle<P>,
    pub instance: InstanceHandle<P>,
}

impl<P: Pipeline> HandlePair<P> {
    pub fn new(mesh: MeshHandle<P>, instance: InstanceHandle<P>) -> Self {
        Self { mesh, instance }
    }
}

struct MultiMeshPipeline<P: Pipeline> {
    pipeline: Arc<P>,
    meshes: SlotMap<MeshKey, InstanceGroup<P>>,
}

impl<P: Pipeline> MultiMeshPipeline<P> {
    pub fn new(pipeline: Arc<P>) -> Self {
        Self {
            pipeline,
            meshes: SlotMap::with_key(),
        }
    }

    pub fn insert_mesh(&mut self, mesh: Arc<Mesh<P::Vertex>>) -> MeshHandle<P> {
        let mesh_instances = InstanceGroup::new(mesh);
        let mesh_key = self.meshes.insert(mesh_instances);
        MeshHandle::new(mesh_key)
    }

    pub fn remove_mesh(&mut self, handle: impl Deref<Target = MeshKey>) -> Option<InstanceGroup<P>> {
        self.meshes.remove(*handle)
    }

    pub fn get_mesh(&self, handle: impl Deref<Target = MeshKey>) -> Option<&InstanceGroup<P>> {
        self.meshes.get(*handle)
    }

    pub fn get_mesh_mut(&mut self, handle: impl Deref<Target = MeshKey>) -> Option<&mut InstanceGroup<P>> {
        self.meshes.get_mut(*handle)
    }
}

trait ErasedPipeline: anymap::any::Any {
    fn render(&self, context: &Context);
}

impl<P: Pipeline + 'static> ErasedPipeline for MultiMeshPipeline<P> {
    fn render(&self, context: &Context) {
        self.meshes.iter().for_each(|(_, instances)| {
            self.pipeline.render(context, instances);
        })
    }
}

impl<T: ErasedPipeline> ErasedPipeline for Arc<T> {
    fn render(&self, context: &Context) {
        self.as_ref().render(context);
    }
}

impl UncheckedAnyExt for dyn ErasedPipeline {
    unsafe fn downcast_ref_unchecked<T: anymap::any::Any>(&self) -> &T {
        unsafe { &*(self as *const Self as *const T) }
    }

    unsafe fn downcast_mut_unchecked<T: anymap::any::Any>(&mut self) -> &mut T {
        unsafe { &mut *(self as *mut Self as *mut T) }
    }

    unsafe fn downcast_unchecked<T: anymap::any::Any>(self: Box<Self>) -> Box<T> {
        unsafe { Box::from_raw(Box::into_raw(self) as *mut T) }
    }
}

struct PipelineWrapper<P: ErasedPipeline>(P);

impl<P: ErasedPipeline> Deref for PipelineWrapper<P> {
    type Target = P;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<P: ErasedPipeline> DerefMut for PipelineWrapper<P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<P: ErasedPipeline> ErasedPipeline for PipelineWrapper<P> {
    fn render(&self, context: &Context) {
        self.0.render(context);
    }
}

impl<T: ErasedPipeline> IntoBox<dyn ErasedPipeline> for PipelineWrapper<T> {
    fn into_box(self) -> Box<dyn ErasedPipeline> {
        Box::new(self.0)
    }
}

specialized_map! {
    pub PipelineMap<P: Pipeline> map of PipelineWrapper<MultiMeshPipeline<P>> as ErasedPipeline;
}

pub struct World {
    context: Context,
    pipelines: PipelineMap,
}

trait FoldWorldResult<T> {
    fn fold_result(self) -> T;
}

impl FoldWorldResult<World> for Result<World, World> {
    fn fold_result(self) -> World {
        self.unwrap_or_else(|world| world)
    }
}

impl World {
    pub fn new(dimensions: Vec2) -> Self {
        Self {
            context: Context::new(dimensions),
            pipelines: Default::default(),
        }
    }

    pub fn insert_pipeline<P: Pipeline>(&mut self, pipeline: Arc<P>) {
        let pipeline = MultiMeshPipeline::new(pipeline);
        let wrapper = PipelineWrapper(pipeline);
        self.pipelines.entry::<P>().or_insert(wrapper);
    }

    pub fn insert_mesh<P: Pipeline>(
        &mut self,
        mesh: Arc<Mesh<P::Vertex>>,
    ) -> Option<MeshHandle<P>> {
        let pipeline = self.pipelines.get_mut::<P>()?;
        let mesh_handle = pipeline.insert_mesh(mesh);
        Some(mesh_handle)
    }

    pub fn remove_mesh<P: Pipeline>(&mut self, mesh_handle: MeshHandle<P>) -> Option<InstanceGroup<P>> {
        self.pipelines.get_mut::<P>()?.remove_mesh(mesh_handle)
    }

    pub fn insert_instance<P: Pipeline>(
        &mut self,
        mesh_handle: MeshHandle<P>,
        attributes: InstanceAttributes,
    ) -> Option<HandlePair<P>> {
        let instance_key = self
            .pipelines
            .get_mut::<P>()?
            .get_mesh_mut(mesh_handle.clone())?
            .insert_instance(attributes);
        Some(HandlePair::new(mesh_handle, instance_key))
    }

    pub fn remove_instance<P: Pipeline>(
        &mut self,
        handle_pair: HandlePair<P>,
    ) -> Option<InstanceAttributes> {
        self.pipelines
            .get_mut::<P>()?
            .get_mesh_mut(handle_pair.mesh)?
            .remove_instance(handle_pair.instance)
    }

    pub fn get_instance<P: Pipeline>(
        &self,
        handle_pair: HandlePair<P>,
    ) -> Option<&InstanceAttributes> {
        self.pipelines
            .get::<P>()?
            .get_mesh(handle_pair.mesh)?
            .get_instance(handle_pair.instance)
    }

    pub fn get_instance_mut<P: Pipeline>(
        &mut self,
        handle_pair: HandlePair<P>,
    ) -> Option<&mut InstanceAttributes> {
        self.pipelines
            .get_mut::<P>()?
            .get_mesh_mut(handle_pair.mesh)?
            .get_instance_mut(handle_pair.instance)
    }

    pub fn insert_uniform_immut<T: Uniform>(&mut self, uniform: T) -> Option<T> {
        self.context
            .uniforms
            .insert(UniformEntry::immutable(uniform))
            .map(|entry| entry.into_inner())
    }

    pub fn insert_uniform_mut<T: Uniform>(&mut self, uniform: T) -> Option<T> {
        self.context
            .uniforms
            .insert(UniformEntry::mutable(uniform))
            .map(|entry| entry.into_inner())
    }

    pub fn insert_sampler<T: Sampler>(&mut self, sampler: T) -> Option<Arc<T>> {
        let shared = Arc::new(sampler);
        self.context.samplers.insert(shared)
    }

    pub fn with_uniform_immut<T: Uniform>(mut self, uniform: T) -> Self {
        self.insert_uniform_immut(uniform);
        self
    }

    pub fn with_uniform_mut<T: Uniform>(mut self, uniform: T) -> Self {
        self.insert_uniform_mut(uniform);
        self
    }

    pub fn with_sampler<T: Sampler>(mut self, sampler: T) -> Self {
        self.insert_sampler(sampler);
        self
    }

    pub fn with_pipeline<P: Pipeline>(mut self, pipeline: Arc<P>) -> Self {
        self.insert_pipeline(pipeline);
        self
    }

    pub fn with_mesh_instances<P: Pipeline>(
        mut self,
        mesh: Arc<Mesh<P::Vertex>>,
        and_then: impl FnOnce(&mut Self, MeshHandle<P>),
    ) -> Result<Self, Self> {
        match self.insert_mesh::<P>(mesh) {
            None => Err(self),
            Some(handle) => {
                and_then(&mut self, handle);
                Ok(self)
            }
        }
    }

    pub fn render(&self) {
        self.pipelines.as_ref().iter().for_each(|pipeline| {
            pipeline.render(&self.context);
        })
    }

    pub fn get_color_buffer_rgba(&self) -> Vec<u8> {
        self.context.buffer.color_buffer_rgba()
    }
}