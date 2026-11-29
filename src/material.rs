use glam::{Vec2, Vec3};
use crate::film::Color;
use crate::texture::Texture;
use std::sync::Arc;

#[derive(Clone)]
pub struct Material {
    pub diffuse: Color,
    pub specular: Color,
    pub shininess: f32,
    pub texture: Option<Arc<Texture>>,
}

impl Material {
    pub fn new(diffuse: Color, specular: Color, shininess: f32) -> Self {
        Self { diffuse, specular, shininess, texture: None, }
    }

    pub fn new_textured(diffuse: Color, specular: Color, shininess: f32, texture: Arc<Texture>,) -> Self {
        Self { diffuse, specular, shininess, texture: Some(texture), }
    }

    pub fn diffuse_at(&self, uv: Vec2) -> Color {
        match &self.texture {
            Some(tex) => tex.sample(uv) * self.diffuse,
            None => self.diffuse,
        }
    }
}

pub fn shade_pixel(
    material: &Material,
    uv: Vec2,
    normal: Vec3,
    light_dir: Vec3,
    view_dir: Vec3,
    light_color: Color,
    light_intensity: f32,
    in_shadow: bool,
) -> Color {
    // If in shadow, this specific light contributes nothing
    if in_shadow {
        return Vec3::ZERO;
    }

    let albedo = material.diffuse_at(uv);

    // Lambert (Diffuse)
    let n_dot_l = normal.dot(light_dir).max(0.0);
    let diffuse = albedo * light_color * light_intensity * n_dot_l;

    // Blinn-Phong (Specular)
    // Only calculate specular if light is hitting front of object (n_dot_l > 0.0)
    let specular = if n_dot_l > 0.0 {
        let half_vector = (light_dir + view_dir).normalize();
        let n_dot_h = normal.dot(half_vector).max(0.0);
        let specular_intensity = n_dot_h.powf(material.shininess);
        material.specular * light_color * light_intensity * specular_intensity
    } else {
        Vec3::ZERO
    };

    diffuse + specular
}