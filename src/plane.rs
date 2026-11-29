use crate::shape::{Shape, HitRecord};
use crate::ray::Ray;
use crate::material::Material;
use glam::{Vec2, Vec3, Mat4};

pub struct Plane {
    pub transform: Mat4,
    pub inverse_transform: Mat4,
    pub material: Material,
}

impl Plane {
    pub fn new(transform: Mat4, material: Material) -> Self {
        Self {
            transform,
            inverse_transform: transform.inverse(),
            material,
        }
    }
}

impl Shape for Plane {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        // transform ray into local space
        let local_ray = ray.transform(self.inverse_transform);
        let e = local_ray.get_origin();
        let d = local_ray.get_direction();
        
        // If ray is parallel to plane, it won't hit
        if d.y.abs() < 1e-6 { return None; } 

        // Intersect with y = 0
        let t = -e.y / d.y;
        if t < t_min || t > t_max { return None; }

        let local_p = local_ray.evaluate_point(t);
        
        // Ensure normal always faces against incoming ray
        let local_n = if d.y < 0.0 { Vec3::Y } else { -Vec3::Y };
        
        // Transform back into world space
        let world_p = self.transform.transform_point3(local_p);
        let world_n = self.inverse_transform.transpose().transform_vector3(local_n).normalize();

        Some(HitRecord {
            t,
            p: world_p,
            normal: world_n,
            uv: Vec2::ZERO,
            material: self.material.clone(),
        })
    }

    fn transform(&self) -> &Mat4 { &self.transform }
    fn inverse_transform(&self) -> &Mat4 { &self.inverse_transform }
}