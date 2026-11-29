use glam::{Vec2, Vec3, Mat4};
use crate::shape::{Shape, HitRecord};
use crate::ray::Ray;
use crate::material::Material;
use std::f32::consts::PI;
use std::fs;

pub struct PolyMesh {
    pub vertices: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub triangles: Vec<[(u32, u32); 3]>, // Each corner is (vertex_index, normal_index)
    pub transform: Mat4,
    pub inverse_transform: Mat4,
    pub material: Material,
}

impl PolyMesh {
    pub fn new(
        vertices: Vec<Vec3>, 
        normals: Vec<Vec3>, 
        triangles: Vec<[(u32, u32); 3]>, 
        transform: Mat4, 
        material: Material
    ) -> Self {
        Self {
            vertices,
            normals,
            triangles,
            transform,
            inverse_transform: transform.inverse(),
            material,
        }
    }

    // fn corners(&self, t: usize) -> [Vec3; 3]{
    //     let [i, j, k] = self.triangles[t];
    //     [self.vertices[i as usize], self.vertices[j as usize], self.vertices[k as usize]]
    // }
}

impl Shape for PolyMesh {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        // Transform ray to local space, just like Sphere and Plane
        let local_ray = ray.transform(self.inverse_transform);
        let e = local_ray.get_origin();
        let d = local_ray.get_direction();

        let mut nearest_hit: Option<(f32, Vec3)> = None;
        let mut closest_t = t_max;

        // Linear search through all triangles
        for &[(v0_idx, n0_idx), (v1_idx, n1_idx), (v2_idx, n2_idx)] in &self.triangles {
            let v0 = self.vertices[v0_idx as usize];
            let v1 = self.vertices[v1_idx as usize];
            let v2 = self.vertices[v2_idx as usize];

            // Edges of the triangle
            let edge1 = v1 - v0;
            let edge2 = v2 - v0;

            // Möller–Trumbore intersection math
            let h = d.cross(edge2);
            let a = edge1.dot(h);

            // If a is near zero, the ray is parallel to the triangle
            if a > -1e-6 && a < 1e-6 {
                continue; 
            }

            let f = 1.0 / a;
            let s = e - v0;
            let u = f * s.dot(h);

            // If u is outside [0, 1], the hit is outside the triangle
            if u < 0.0 || u > 1.0 {
                continue;
            }

            let q = s.cross(edge1);
            let v = f * d.dot(q);

            // If v is outside [0, 1] or u + v > 1, it's outside the triangle
            if v < 0.0 || u + v > 1.0 {
                continue;
            }

            // Calculate t to see where the intersection point is on the ray
            let t = f * edge2.dot(q);

            // Ensure the hit is valid, and is the closest one so far
            if t > t_min && t < closest_t {
                closest_t = t;

                // Interpolate the face normal using barycentric coordinates
                let w = 1.0 - u - v;
                let n0 = self.normals[n0_idx as usize];
                let n1 = self.normals[n1_idx as usize];
                let n2 = self.normals[n2_idx as usize];
                
                let local_normal = (w * n0 + u * n1 + v * n2).normalize();
                
                nearest_hit = Some((t, local_normal));
            }
        }

        // If we hit a triangle, transform the hit data back to world space
        if let Some((t, local_normal)) = nearest_hit {
            let local_p = local_ray.evaluate_point(t);
            let world_p = self.transform.transform_point3(local_p);
            
            // Normals are transformed by the inverse transpose of the matrix
            let world_n = self.inverse_transform.transpose().transform_vector3(local_normal).normalize();

            return Some(HitRecord {
                t,
                p: world_p,
                normal: world_n,
                uv: Vec2::ZERO,
                material: self.material.clone(),
            });
        }

        None
    }

    fn transform(&self) -> &Mat4 { &self.transform }
    fn inverse_transform(&self) -> &Mat4 { &self.inverse_transform }
}

pub fn create_test_pyramid(transform: Mat4, material: Material) -> PolyMesh {
    // Corners
    let vertices = vec![
        Vec3::new(0.0, 1.0, 0.0),    // Top
        Vec3::new(-1.0, 0.0, 1.0),   // Front-Left base
        Vec3::new(1.0, 0.0, 1.0),    // Front-Right base
        Vec3::new(1.0, 0.0, -1.0),   // Back-Right base
        Vec3::new(-1.0, 0.0, -1.0),  // Back-Left base
    ];

    // Face normals
    let normals = vec![
        Vec3::new(0.0, -1.0, 0.0),             // Base normal (pointing down)
        Vec3::new(0.0, 1.0, 1.0).normalize(),  // Front face normal
        Vec3::new(1.0, 1.0, 0.0).normalize(),  // Right face normal
        Vec3::new(0.0, 1.0, -1.0).normalize(), // Back face normal
        Vec3::new(-1.0, 1.0, 0.0).normalize(), // Left face normal
    ];

    // 6 Triangles total
    let triangles = vec![
        // Front Face (uses normal 1)
        [(0, 1), (1, 1), (2, 1)],
        // Right Face (uses normal 2)
        [(0, 2), (2, 2), (3, 2)],
        // Back Face (uses normal 3)
        [(0, 3), (3, 3), (4, 3)],
        // Left Face (uses normal 4)
        [(0, 4), (4, 4), (1, 4)],
        // Base (2 triangles to make a square, uses normal 0)
        [(1, 0), (4, 0), (3, 0)],
        [(1, 0), (3, 0), (2, 0)],
    ];

    PolyMesh::new(vertices, normals, triangles, transform, material)
}

pub fn create_test_sphere(
    transform: Mat4, 
    material: Material, 
    lat_bands: u32, 
    lon_bands: u32
) -> PolyMesh {
    let mut vertices = Vec::new();
    let mut normals = Vec::new();
    let mut triangles = Vec::new();

    // Generate vertices and shared normals
    for lat in 0..=lat_bands {
        let theta = lat as f32 * PI / lat_bands as f32;
        let sin_theta = theta.sin();
        let cos_theta = theta.cos();

        for lon in 0..=lon_bands {
            let phi = lon as f32 * 2.0 * PI / lon_bands as f32;
            let sin_phi = phi.sin();
            let cos_phi = phi.cos();

            let x = cos_phi * sin_theta;
            let y = cos_theta;
            let z = sin_phi * sin_theta;

            // For a unit sphere at the origin, the normal is just the normalized position
            let normal = Vec3::new(x, y, z);
            vertices.push(normal); // Radius of 1.0
            normals.push(normal);
        }
    }

    // Connect the vertices into triangles
    for lat in 0..lat_bands {
        for lon in 0..lon_bands {
            let first = (lat * (lon_bands + 1)) + lon;
            let second = first + lon_bands + 1;

            // Both the vertex index and normal index are exactly the same 
            // since we generated them 1-to-1 in the arrays above
            triangles.push([
                (first, first),
                (second, second),
                (first + 1, first + 1)
            ]);
            
            triangles.push([
                (second, second),
                (second + 1, second + 1),
                (first + 1, first + 1)
            ]);
        }
    }

    PolyMesh::new(vertices, normals, triangles, transform, material)
}

pub fn load_obj(
    file_path: &str, 
    transform: Mat4, 
    material: Material
) -> PolyMesh {
    let text = fs::read_to_string(file_path)
        .expect("Failed to read the .obj file");

    let mut vertices = Vec::new();
    let mut normals = Vec::new();
    let mut triangles = Vec::new();

    for line in text.lines() {
        let mut w = line.split_whitespace();
        match w.next() {
            Some("v") => {
                let p: Vec<f32> = w.map(|s| s.parse().unwrap()).collect();
                vertices.push(Vec3::new(p[0], p[1], p[2]));
            }
            Some("vn") => {
                let n: Vec<f32> = w.map(|s| s.parse().unwrap()).collect();
                // Normalize it immediately just to be safe from bad exporter data
                normals.push(Vec3::new(n[0], n[1], n[2]).normalize()); 
            }
            Some("f") => {
                let mut face_corners = Vec::new();
                
                for s in w {
                    // Split "vertex/uv/normal" into parts
                    let parts: Vec<&str> = s.split('/').collect();
                    
                    // The first part is always the vertex index
                    let v_idx = parts[0].parse::<u32>().unwrap() - 1;
                    
                    // The third part (index 2) is the normal index.
                    // We check the length in case a file omits them.
                    let n_idx = if parts.len() >= 3 && !parts[2].is_empty() {
                        parts[2].parse::<u32>().unwrap() - 1
                    } else {
                        panic!("OBJ file is missing vertex normals. Please export with normals included.");
                    };
                    
                    face_corners.push((v_idx, n_idx));
                }

                // Triangle fan: Converts polygons (like quads) into triangles
                if face_corners.len() >= 3 {
                    for i in 1..face_corners.len() - 1 {
                        triangles.push([
                            face_corners[0], 
                            face_corners[i], 
                            face_corners[i + 1]
                        ]);
                    }
                }
            }
            _ => {} // Ignore vt (UVs), g (groups), mtllib (materials), etc.
        }
    }

    PolyMesh::new(vertices, normals, triangles, transform, material)
}