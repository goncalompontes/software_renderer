pub mod group;

pub use group::InstanceGroup;
use slotmap::new_key_type;
use std::marker::PhantomData;
use std::ops::Deref;
use glam::Mat4;
use crate::pipeline::Pipeline;

new_key_type! {
    pub struct InstanceKey;
}

#[derive(Copy, Clone)]
pub struct InstanceHandle<P: Pipeline + ?Sized>(InstanceKey, PhantomData<P>);

impl<P: Pipeline + ?Sized> Deref for InstanceHandle<P> {
    type Target = InstanceKey;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<P: Pipeline + ?Sized> InstanceHandle<P> {
    pub fn new(instance_key: InstanceKey) -> Self {
        Self(instance_key, PhantomData)
    }
}

#[derive(Copy, Clone, Default)]
pub struct InstanceAttributes {
    pub transform: Mat4,
}