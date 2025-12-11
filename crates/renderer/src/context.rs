use glam::Vec2;
use std::sync::Arc;
use crate::buffer::AtomicFrameBuffer;
use crate::Color;
use crate::storage::{Sampler, Uniform, UniformEntry};
use crate::storage::uniform::{Ref, Mut};
use specialized_map::specialized_map;

specialized_map! {
    pub(crate) UniformStorage<T: Uniform> map of UniformEntry<T>;
    pub(crate) SamplerStorage<T: Sampler> map of Arc<T>;
}

pub struct Context {
    pub dimensions: Vec2,
    pub(crate) uniforms: UniformStorage,
    pub(crate) samplers: SamplerStorage,
    pub(crate) buffer: AtomicFrameBuffer,
}

impl Context {
    pub fn new(dimensions: Vec2) -> Self {
        Self {
            dimensions,
            uniforms: UniformStorage::default(),
            samplers: SamplerStorage::default(),
            buffer: AtomicFrameBuffer::new(dimensions),
        }
    }

    pub fn uniform<T: Uniform + 'static>(&'_ self) -> Ref<'_, T> {
        self.uniforms.get().expect("Tried accessing (immutably) a uniform that was not initialized").as_ref()
    }

    pub fn uniform_mut<T: Uniform + 'static>(&'_ mut self) -> Mut<'_, T> {
        self.uniforms.get_mut().expect("Tried accessing (mutably) a uniform that was not initialized/ is not mutable").as_mut()
    }

    pub fn sampler<T: Sampler + 'static>(&'_ self) -> Ref<'_, Arc<T>> {
        self.samplers.get::<T>().expect("Tried accessing a sampler that was not initialized").into()
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
    }

    pub fn test_and_set_depth(&self, x: usize, y: usize, depth: f32, color: Color) {
        self.buffer.test_and_set(x, y, depth, color);
    }

    pub fn test_and_apply_depth(&self, x: usize, y: usize, depth: f32, color: Color) {
        self.buffer.test_and_apply(x, y, depth, color);
    }

    pub fn read_depth(&self, x: usize, y: usize) -> f32 {
        self.buffer.get_depth(x, y)
    }
}