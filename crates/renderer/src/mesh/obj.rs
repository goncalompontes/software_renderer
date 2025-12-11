use super::{loader::MeshLoader, vertex::TryIntoStdVertex, compact_mesh, Mesh, MeshGroup};
use glam::{Vec2, Vec3A};
use obj::{Obj, ObjError};
use std::collections::HashMap;
use std::path::Path;

#[derive(Clone)]
pub struct ObjVertex {
    pub position: Vec3A,
    pub normal: Option<Vec3A>,
    pub uv: Option<Vec2>,
}

impl TryIntoStdVertex for ObjVertex {
    fn try_into_std_vertex(triangle: crate::Triplet<Self>) -> Result<crate::Triplet<super::StdVertex>, ()> {
        let uv0 = triangle.0.uv.ok_or(())?;
        let uv1 = triangle.1.uv.ok_or(())?;
        let uv2 = triangle.2.uv.ok_or(())?;

        let normal = triangle
            .0
            .normal
            .or(triangle.1.normal)
            .or(triangle.2.normal)
            .unwrap_or_else(|| {
                (triangle.1.position - triangle.0.position)
                    .cross(triangle.2.position - triangle.0.position)
                    .normalize()
            });

        let sv0 = super::StdVertex {
            position: triangle.0.position,
            normal,
            uv: uv0,
        };
        let sv1 = super::StdVertex {
            position: triangle.1.position,
            normal,
            uv: uv1,
        };
        let sv2 = super::StdVertex {
            position: triangle.2.position,
            normal,
            uv: uv2,
        };

        Ok((sv0, sv1, sv2))
    }
}

pub struct ObjLoader;

impl MeshLoader for ObjLoader {
    type Vertex = ObjVertex;
    type Error = ObjError;

    fn load(path: impl AsRef<Path>) -> Result<MeshGroup<Self::Vertex>, Self::Error> {
        let mut group = MeshGroup::new();
        let obj = Obj::load(path)?;

        for object in obj.data.objects {
            let object_name = object.name;
            let mut vertices = Vec::new();
            let mut indices = Vec::new();
            let mut vertex_map = HashMap::new();

            for group_data in object.groups {
                for poly in group_data.polys {
                    let poly_indices: Vec<_> = poly
                        .0
                        .iter()
                        .map(|idx| {
                            let key = (idx.0, idx.1, idx.2);

                            if let Some(&existing_idx) = vertex_map.get(&key) {
                                existing_idx
                            } else {
                                let pos_idx = idx.0;
                                let uv_idx = idx.1;
                                let normal_idx = idx.2;

                                let position = Vec3A::from(obj.data.position[pos_idx]);
                                let uv = uv_idx.map(|i| Vec2::from(obj.data.texture[i]));
                                let normal = normal_idx.map(|i| Vec3A::from(obj.data.normal[i]));

                                let vertex = ObjVertex {
                                    position,
                                    normal,
                                    uv,
                                };
                                let new_idx = vertices.len() as u32;
                                vertices.push(vertex);
                                vertex_map.insert(key, new_idx);
                                new_idx
                            }
                        })
                        .collect();

                    let len = poly_indices.len();
                    match len {
                        3 => indices.extend(poly_indices),
                        4 => {
                            indices.push(poly_indices[0]);
                            indices.push(poly_indices[1]);
                            indices.push(poly_indices[2]);
                            indices.push(poly_indices[0]);
                            indices.push(poly_indices[2]);
                            indices.push(poly_indices[3]);
                        }
                        _ if len > 4 => {
                            for i in 1..len - 1 {
                                indices.push(poly_indices[0]);
                                indices.push(poly_indices[i]);
                                indices.push(poly_indices[i + 1]);
                            }
                        }
                        _ => {}
                    }
                }
            }

            if !indices.is_empty() {
                let (vertices, indices) =
                    compact_mesh(vertices.as_ref(), indices.as_ref()).expect("compact mesh failed");
                let mesh = Mesh { vertices, indices };
                group.add(object_name, mesh);
            }
        }

        Ok(group)
    }
}