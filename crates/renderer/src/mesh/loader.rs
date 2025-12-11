use std::path::Path;
use super::MeshGroup;

pub trait MeshLoader {
    type Vertex;
    type Error;
    fn load(path: impl AsRef<Path>) -> Result<MeshGroup<Self::Vertex>, Self::Error>;
}