use crate::shape::{Shape, HitRecord};
use crate::ray::Ray;
use glam::{Vec2, Vec3, Mat4};
use crate::material::Material;
use std::f32::consts::PI;

pub struct Sphere {
    pub transform: Mat4,
    pub inverse_transform: Mat4,
    pub material: Material,
}

impl Sphere {
    pub fn new(transform: Mat4, material: Material) -> Self {
        Self {
            transform,
            inverse_transform: transform.inverse(),
            material,
        }
    }

    pub fn sphere_uv(local_point: Vec3) -> Vec2 {
        // Normalize for safety against floating-point drift on the unit sphere
        let p = local_point.normalize();

        let alpha = p.x.atan2(p.z); // [-PI, PI]
        let theta = p.y.clamp(-1.0, 1.0).acos(); // [0, PI], 0 at +Y (North Pole)

        let u = 0.5 + alpha / (2.0 * PI);
        let v = theta / PI;

        Vec2::new(u, v)
    }
}

impl Shape for Sphere {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        // Transform ray to local space
        let local_ray = ray.transform(self.inverse_transform);
        let e = local_ray.get_origin();
        let d = local_ray.get_direction();

        // Unit sphere math (r = 1.0, c = 0,0,0)
        let a = d.dot(d);
        let b = 2.0 * d.dot(e);
        let c = e.dot(e) - 1.0;
        let disc = b * b - 4.0 * a * c;
        if disc < 0.0 { return None; }

        let sq = disc.sqrt();
        let mut t = (-b - sq) / (2.0 * a);
        if t < t_min || t > t_max {
            t = (-b + sq) / (2.0 * a);
            if t < t_min || t > t_max { return None; }
        }

        // Local hit point and normal
        let local_p = local_ray.evaluate_point(t);
        let local_n = local_p; // For a unit sphere at the origin, the normal is just the point

        // Transform back to world space
        let world_p = self.transform.transform_point3(local_p);
        
        // Normals transformed by inverse transpose of matrix
        let world_n = self.inverse_transform.transpose().transform_vector3(local_n).normalize();

        Some(HitRecord {
            t,
            p: world_p,
            normal: world_n,
            uv: Self::sphere_uv(local_p),
            material: self.material.clone(),
        })
    }

    fn transform(&self) -> &Mat4 { &self.transform }
    fn inverse_transform(&self) -> &Mat4 { &self.inverse_transform }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sphere_hit() {
        let transform = Mat4::from_translation(Vec3::new(0.0, 0.0, -5.0));
        let mat = Material::new(Vec3::ONE, Vec3::ZERO, 1.0);
        let sphere = Sphere::new(transform, mat);
        let ray = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));

        let hit = sphere.hit(&ray, 0.001, f32::INFINITY);
        assert!(hit.is_some());

        let h = hit.unwrap();
        assert!((h.t - 4.0).abs() < 1e-5);
    }
}