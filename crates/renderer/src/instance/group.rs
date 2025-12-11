use std::ops::Deref;
use slotmap::SlotMap;
use std::sync::Arc;
use crate::mesh::Mesh;
use crate::pipeline::Pipeline;
use super::{InstanceAttributes, InstanceHandle, InstanceKey};

pub struct InstanceGroup<P: Pipeline + ?Sized> {
    pub mesh: Arc<Mesh<P::Vertex>>,
    pub(crate) instances: SlotMap<InstanceKey, InstanceAttributes>,
}

impl<P: Pipeline> InstanceGroup<P> {
    pub fn new(mesh: Arc<Mesh<P::Vertex>>) -> Self {
        Self {
            mesh,
            instances: SlotMap::with_key(),
        }
    }

    pub fn insert_instance(&mut self, attributes: InstanceAttributes) -> InstanceHandle<P> {
        let key = self.instances.insert(attributes);
        InstanceHandle::new(key)
    }

    pub fn remove_instance(
        &mut self,
        handle: impl Deref<Target = InstanceKey>,
    ) -> Option<InstanceAttributes> {
        self.instances.remove(*handle)
    }

    pub fn get_instance(
        &self,
        handle: impl Deref<Target = InstanceKey>,
    ) -> Option<&InstanceAttributes> {
        self.instances.get(*handle)
    }

    pub fn get_instance_mut(
        &mut self,
        handle: impl Deref<Target = InstanceKey>,
    ) -> Option<&mut InstanceAttributes> {
        self.instances.get_mut(*handle)
    }
}