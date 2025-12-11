pub mod loader;
pub mod vertex;
pub mod obj;
mod builder;

use crate::Pipeline;
use indexmap::IndexMap;
use slotmap::new_key_type;
use std::collections::HashMap;
use std::marker::PhantomData;
use std::ops::Deref;
use std::sync::Arc;
pub use vertex::{StdVertex, TryIntoStdVertex};
pub use builder::MeshBuilder;

new_key_type! {
    pub struct MeshKey;
}

#[derive(Copy)]
pub struct MeshHandle<P: Pipeline>(MeshKey, PhantomData<P>);

impl<P: Pipeline> Deref for MeshHandle<P> {
    type Target = MeshKey;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<P: Pipeline> Clone for MeshHandle<P> {
    fn clone(&self) -> Self {
        Self(self.0, PhantomData)
    }
}

impl<P: Pipeline> MeshHandle<P> {
    pub fn new(key: MeshKey) -> Self {
        Self(key, PhantomData)
    }
}

pub struct Mesh<V> {
    pub vertices: Vec<V>,
    pub indices: Vec<usize>,
}

pub struct MeshGroup<V> {
    inner: IndexMap<String, Arc<Mesh<V>>>,
}

pub trait TryAsStdMesh<V: TryIntoStdVertex + Clone>: Sized {
    fn try_as_std_mesh(&self) -> Result<Mesh<StdVertex>, ()>;
}

impl<V: TryIntoStdVertex + Clone> TryAsStdMesh<V> for Mesh<V> {
    fn try_as_std_mesh(&self) -> Result<Mesh<StdVertex>, ()> {
        if self.indices.len() % 3 != 0 {
            return Err(());
        }

        let mut old_to_new: HashMap<usize, usize> = HashMap::with_capacity(self.indices.len());
        let mut new_vertices: Vec<StdVertex> = Vec::new();
        let mut new_indices: Vec<usize> = Vec::with_capacity(self.indices.len());

        use itertools::Itertools;
        for (ia, ib, ic) in self.indices.iter().tuples() {
            let ia = *ia;
            let ib = *ib;
            let ic = *ic;

            let vlen = self.vertices.len();
            if ia >= vlen || ib >= vlen || ic >= vlen {
                return Err(());
            }

            let tri = (
                self.vertices[ia].clone(),
                self.vertices[ib].clone(),
                self.vertices[ic].clone(),
            );

            let (sv0, sv1, sv2) = V::try_into_std_vertex(tri)?;

            let mut map_and_push = |old_idx: usize, sv: StdVertex| -> usize {
                if let Some(&new_idx) = old_to_new.get(&old_idx) {
                    new_idx
                } else {
                    let new_idx = new_vertices.len();
                    new_vertices.push(sv);
                    old_to_new.insert(old_idx, new_idx);
                    new_idx
                }
            };

            let n0 = map_and_push(ia, sv0);
            let n1 = map_and_push(ib, sv1);
            let n2 = map_and_push(ic, sv2);

            new_indices.push(n0);
            new_indices.push(n1);
            new_indices.push(n2);
        }

        Ok(Mesh {
            vertices: new_vertices,
            indices: new_indices,
        })
    }
}

impl<V> MeshGroup<V> {
    pub fn new() -> Self {
        Self {
            inner: IndexMap::new(),
        }
    }

    pub fn add(&mut self, name: String, mesh: Mesh<V>) {
        self.inner.insert(name, Arc::new(mesh));
    }

    pub fn get(&self, name: &str) -> Option<Arc<Mesh<V>>> {
        self.inner.get(name).cloned()
    }

    pub fn get_index(&self, index: usize) -> Option<Arc<Mesh<V>>> {
        self.inner.get_index(index).map(|(_, v)| v.clone())
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, Arc<Mesh<V>>)> {
        self.inner.iter().map(|(k, v)| (k.as_str(), v.clone()))
    }

    pub fn try_as_std(&self) -> Result<MeshGroup<StdVertex>, ()>
    where
        V: TryIntoStdVertex + Clone
    {
        let mut group = MeshGroup::<StdVertex>::new();
        self.inner.iter().for_each(|(name, mesh)| {
            if let Ok(std_mesh) = mesh.as_ref().try_as_std_mesh() {
                group.add(name.clone(), std_mesh);
            }
        });
        Ok(group)
    }
}

impl<V> Default for MeshGroup<V> {
    fn default() -> Self {
        Self::new()
    }
}

pub fn compact_mesh<V: Clone>(
    all_vertices: &[V],
    indices: &[u32],
) -> Result<(Vec<V>, Vec<usize>), String> {
    let mut old_to_new: HashMap<usize, usize> = HashMap::with_capacity(indices.len());
    let mut compacted_vertices: Vec<V> = Vec::new();
    let mut new_indices: Vec<usize> = Vec::with_capacity(indices.len());

    for &old_idx in indices {
        if old_idx >= all_vertices.len() as u32 {
            return Err(format!(
                "index {} out of bounds (len={})",
                old_idx,
                all_vertices.len()
            ));
        }

        let old_idx_usize = old_idx as usize;
        let new_idx = match old_to_new.get(&old_idx_usize) {
            Some(&ni) => ni,
            None => {
                let ni = compacted_vertices.len();
                compacted_vertices.push(all_vertices[old_idx_usize].clone());
                old_to_new.insert(old_idx_usize, ni);
                ni
            }
        };

        new_indices.push(new_idx);
    }

    Ok((compacted_vertices, new_indices))
}