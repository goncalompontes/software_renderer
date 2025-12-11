pub use crate::buffer::AtomicFrameBuffer;
pub use crate::color::Color;
pub use crate::context::Context;
pub use crate::instance::{InstanceAttributes, InstanceHandle, InstanceKey};
pub use crate::mesh::{Mesh, MeshGroup, MeshKey, StdVertex, TryAsStdMesh, TryIntoStdVertex};
pub use crate::pipeline::Pipeline;
pub use crate::render::{OutputVertex, Interpolable};
pub use crate::storage::{Sampler, Uniform};
pub use crate::world::World;

pub mod buffer;
pub mod color;
pub mod context;
pub mod instance;
pub mod mesh;
pub mod pipeline;
pub mod storage;
pub mod world;
pub mod render;

pub type Triplet<T> = (T, T, T);