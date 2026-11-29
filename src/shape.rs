use glam::{Vec2, Vec3, Mat4};
use crate::ray::Ray;
use crate::material::Material;

// Contains all the information a shader needs to calculate lighting
pub struct HitRecord {
    pub t: f32,          // Distance along ray to intersection
    pub p: Vec3,         // World-space intersection point
    pub normal: Vec3,    // World-space surface normal
    pub uv: Vec2,
    pub material: Material,
}

pub trait Shape: Sync + Send {
    // Tests if ray hits shape within valid t range
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord>;

    fn transform(&self) -> &Mat4;
    fn inverse_transform(&self) -> &Mat4;
}