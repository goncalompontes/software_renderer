use glam::{Vec2, Vec3A};
use std::sync::Arc;
use crate::{Mesh, StdVertex};

pub struct MeshBuilder;

impl MeshBuilder {
    /// Create a simple triangle in the XY plane
    pub fn triangle() -> Arc<Mesh<StdVertex>> {
        Arc::new(Mesh {
            vertices: vec![
                StdVertex {
                    position: Vec3A::new(0.0, 0.5, 0.0),
                    normal: Vec3A::Z,
                    uv: Vec2::new(0.5, 1.0),
                },
                StdVertex {
                    position: Vec3A::new(-0.5, -0.5, 0.0),
                    normal: Vec3A::Z,
                    uv: Vec2::new(0.0, 0.0),
                },
                StdVertex {
                    position: Vec3A::new(0.5, -0.5, 0.0),
                    normal: Vec3A::Z,
                    uv: Vec2::new(1.0, 0.0),
                },
            ],
            indices: vec![0, 1, 2],
        })
    }

    /// Create a quad (2 triangles) in the XY plane
    pub fn quad() -> Arc<Mesh<StdVertex>> {
        Arc::new(Mesh {
            vertices: vec![
                StdVertex {
                    position: Vec3A::new(-0.5, 0.5, 0.0),
                    normal: Vec3A::Z,
                    uv: Vec2::new(0.0, 1.0),
                },
                StdVertex {
                    position: Vec3A::new(0.5, 0.5, 0.0),
                    normal: Vec3A::Z,
                    uv: Vec2::new(1.0, 1.0),
                },
                StdVertex {
                    position: Vec3A::new(0.5, -0.5, 0.0),
                    normal: Vec3A::Z,
                    uv: Vec2::new(1.0, 0.0),
                },
                StdVertex {
                    position: Vec3A::new(-0.5, -0.5, 0.0),
                    normal: Vec3A::Z,
                    uv: Vec2::new(0.0, 0.0),
                },
            ],
            indices: vec![0, 1, 2, 0, 2, 3],
        })
    }

    /// Create a cube centered at origin with side length 1.0
    pub fn cube() -> Arc<Mesh<StdVertex>> {
        let s = 0.5; // half size

        let vertices = vec![
            // Front face (Z+)
            StdVertex { position: Vec3A::new(-s, -s, s), normal: Vec3A::Z, uv: Vec2::new(0.0, 0.0) },
            StdVertex { position: Vec3A::new(s, -s, s), normal: Vec3A::Z, uv: Vec2::new(1.0, 0.0) },
            StdVertex { position: Vec3A::new(s, s, s), normal: Vec3A::Z, uv: Vec2::new(1.0, 1.0) },
            StdVertex { position: Vec3A::new(-s, s, s), normal: Vec3A::Z, uv: Vec2::new(0.0, 1.0) },

            // Back face (Z-)
            StdVertex { position: Vec3A::new(s, -s, -s), normal: Vec3A::NEG_Z, uv: Vec2::new(0.0, 0.0) },
            StdVertex { position: Vec3A::new(-s, -s, -s), normal: Vec3A::NEG_Z, uv: Vec2::new(1.0, 0.0) },
            StdVertex { position: Vec3A::new(-s, s, -s), normal: Vec3A::NEG_Z, uv: Vec2::new(1.0, 1.0) },
            StdVertex { position: Vec3A::new(s, s, -s), normal: Vec3A::NEG_Z, uv: Vec2::new(0.0, 1.0) },

            // Top face (Y+)
            StdVertex { position: Vec3A::new(-s, s, s), normal: Vec3A::Y, uv: Vec2::new(0.0, 0.0) },
            StdVertex { position: Vec3A::new(s, s, s), normal: Vec3A::Y, uv: Vec2::new(1.0, 0.0) },
            StdVertex { position: Vec3A::new(s, s, -s), normal: Vec3A::Y, uv: Vec2::new(1.0, 1.0) },
            StdVertex { position: Vec3A::new(-s, s, -s), normal: Vec3A::Y, uv: Vec2::new(0.0, 1.0) },

            // Bottom face (Y-)
            StdVertex { position: Vec3A::new(-s, -s, -s), normal: Vec3A::NEG_Y, uv: Vec2::new(0.0, 0.0) },
            StdVertex { position: Vec3A::new(s, -s, -s), normal: Vec3A::NEG_Y, uv: Vec2::new(1.0, 0.0) },
            StdVertex { position: Vec3A::new(s, -s, s), normal: Vec3A::NEG_Y, uv: Vec2::new(1.0, 1.0) },
            StdVertex { position: Vec3A::new(-s, -s, s), normal: Vec3A::NEG_Y, uv: Vec2::new(0.0, 1.0) },

            // Right face (X+)
            StdVertex { position: Vec3A::new(s, -s, s), normal: Vec3A::X, uv: Vec2::new(0.0, 0.0) },
            StdVertex { position: Vec3A::new(s, -s, -s), normal: Vec3A::X, uv: Vec2::new(1.0, 0.0) },
            StdVertex { position: Vec3A::new(s, s, -s), normal: Vec3A::X, uv: Vec2::new(1.0, 1.0) },
            StdVertex { position: Vec3A::new(s, s, s), normal: Vec3A::X, uv: Vec2::new(0.0, 1.0) },

            // Left face (X-)
            StdVertex { position: Vec3A::new(-s, -s, -s), normal: Vec3A::NEG_X, uv: Vec2::new(0.0, 0.0) },
            StdVertex { position: Vec3A::new(-s, -s, s), normal: Vec3A::NEG_X, uv: Vec2::new(1.0, 0.0) },
            StdVertex { position: Vec3A::new(-s, s, s), normal: Vec3A::NEG_X, uv: Vec2::new(1.0, 1.0) },
            StdVertex { position: Vec3A::new(-s, s, -s), normal: Vec3A::NEG_X, uv: Vec2::new(0.0, 1.0) },
        ];

        let indices = vec![
            // Front
            0, 1, 2, 0, 2, 3,
            // Back
            4, 5, 6, 4, 6, 7,
            // Top
            8, 9, 10, 8, 10, 11,
            // Bottom
            12, 13, 14, 12, 14, 15,
            // Right
            16, 17, 18, 16, 18, 19,
            // Left
            20, 21, 22, 20, 22, 23,
        ];

        Arc::new(Mesh { vertices, indices })
    }

    /// Create a sphere using UV subdivision
    pub fn sphere(radius: f32, subdivisions: u32) -> Arc<Mesh<StdVertex>> {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        let sub = subdivisions.max(3) as f32;

        for lat in 0..=subdivisions {
            let lat_f = lat as f32 / sub;
            let theta = std::f32::consts::PI * lat_f;
            let sin_theta = theta.sin();
            let cos_theta = theta.cos();

            for lon in 0..=subdivisions {
                let lon_f = lon as f32 / sub;
                let phi = 2.0 * std::f32::consts::PI * lon_f;
                let sin_phi = phi.sin();
                let cos_phi = phi.cos();

                let x = cos_phi * sin_theta;
                let y = cos_theta;
                let z = sin_phi * sin_theta;

                let normal = Vec3A::new(x, y, z);
                let position = normal * radius;

                vertices.push(StdVertex {
                    position,
                    normal,
                    uv: Vec2::new(lon_f, lat_f),
                });
            }
        }

        for lat in 0..subdivisions {
            for lon in 0..subdivisions {
                let a = lat * (subdivisions + 1) + lon;
                let b = a + 1;
                let c = a + subdivisions + 1;
                let d = c + 1;

                indices.push(a as usize);
                indices.push(c as usize);
                indices.push(b as usize);

                indices.push(b as usize);
                indices.push(c as usize);
                indices.push(d as usize);
            }
        }

        Arc::new(Mesh { vertices, indices })
    }

    /// Create a plane (quad) with optional grid subdivisions
    pub fn plane(width: f32, height: f32, subdivisions: u32) -> Arc<Mesh<StdVertex>> {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        let sub = (subdivisions + 1) as f32;
        let hw = width * 0.5;
        let hh = height * 0.5;

        // Generate vertices
        for y in 0..=subdivisions {
            for x in 0..=subdivisions {
                let xf = x as f32 / sub;
                let yf = y as f32 / sub;

                let px = -hw + width * xf;
                let py = -hh + height * yf;

                vertices.push(StdVertex {
                    position: Vec3A::new(px, py, 0.0),
                    normal: Vec3A::Z,
                    uv: Vec2::new(xf, yf),
                });
            }
        }

        // Generate indices
        let stride = subdivisions + 1;
        for y in 0..subdivisions {
            for x in 0..subdivisions {
                let a = (y * stride + x) as usize;
                let b = a + 1;
                let c = a + stride as usize;
                let d = c + 1;

                indices.push(a);
                indices.push(c);
                indices.push(b);

                indices.push(b);
                indices.push(c);
                indices.push(d);
            }
        }

        Arc::new(Mesh { vertices, indices })
    }

    /// Create a cylinder
    pub fn cylinder(radius: f32, height: f32, segments: u32) -> Arc<Mesh<StdVertex>> {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        let seg = segments as f32;
        let half_height = height * 0.5;

        // Side vertices
        for i in 0..=segments {
            let angle = 2.0 * std::f32::consts::PI * (i as f32) / seg;
            let x = angle.cos() * radius;
            let z = angle.sin() * radius;

            // Top
            vertices.push(StdVertex {
                position: Vec3A::new(x, half_height, z),
                normal: Vec3A::new(x, 0.0, z).normalize(),
                uv: Vec2::new(i as f32 / seg, 1.0),
            });

            // Bottom
            vertices.push(StdVertex {
                position: Vec3A::new(x, -half_height, z),
                normal: Vec3A::new(x, 0.0, z).normalize(),
                uv: Vec2::new(i as f32 / seg, 0.0),
            });
        }

        // Side faces
        for i in 0..segments {
            let base = (i * 2) as usize;
            let next_base = ((i + 1) * 2) as usize;

            indices.push(base);
            indices.push(base + 1);
            indices.push(next_base);

            indices.push(next_base);
            indices.push(base + 1);
            indices.push(next_base + 1);
        }

        // Top cap center
        let top_center = vertices.len();
        vertices.push(StdVertex {
            position: Vec3A::new(0.0, half_height, 0.0),
            normal: Vec3A::Y,
            uv: Vec2::new(0.5, 0.5),
        });

        // Bottom cap center
        let bottom_center = vertices.len();
        vertices.push(StdVertex {
            position: Vec3A::new(0.0, -half_height, 0.0),
            normal: Vec3A::NEG_Y,
            uv: Vec2::new(0.5, 0.5),
        });

        // Top cap
        for i in 0..segments {
            indices.push(top_center);
            indices.push(((i + 1) * 2) as usize);
            indices.push((i * 2) as usize);
        }

        // Bottom cap
        for i in 0..segments {
            indices.push(bottom_center);
            indices.push((i * 2 + 1) as usize);
            indices.push(((i + 1) * 2 + 1) as usize);
        }

        Arc::new(Mesh { vertices, indices })
    }

    /// Create a simple pyramid (square base)
    pub fn pyramid(base_size: f32, height: f32) -> Arc<Mesh<StdVertex>> {
        let s = base_size * 0.5;
        let h = height * 0.5;

        let vertices = vec![
            // Base vertices
            StdVertex { position: Vec3A::new(-s, -h, -s), normal: Vec3A::NEG_Y, uv: Vec2::new(0.0, 0.0) },
            StdVertex { position: Vec3A::new(s, -h, -s), normal: Vec3A::NEG_Y, uv: Vec2::new(1.0, 0.0) },
            StdVertex { position: Vec3A::new(s, -h, s), normal: Vec3A::NEG_Y, uv: Vec2::new(1.0, 1.0) },
            StdVertex { position: Vec3A::new(-s, -h, s), normal: Vec3A::NEG_Y, uv: Vec2::new(0.0, 1.0) },

            // Apex
            StdVertex { position: Vec3A::new(0.0, h, 0.0), normal: Vec3A::Y, uv: Vec2::new(0.5, 0.5) },
        ];

        let indices = vec![
            // Base
            0, 2, 1,
            0, 3, 2,

            // Front face
            0, 1, 4,

            // Right face
            1, 2, 4,

            // Back face
            2, 3, 4,

            // Left face
            3, 0, 4,
        ];

        Arc::new(Mesh { vertices, indices })
    }
}