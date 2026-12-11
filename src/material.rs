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

    pub is_dielectric: bool,
    pub ior: f32,
    /// Beer-Lambert absorption coefficient (sigma) per unit distance for RGB
    pub absorption: Vec3,
    /// Wavelength IOR spread (delta_n) for chromatic dispersion ("fire")
    pub dispersion: f32,
}

impl Material {
    pub fn new(diffuse: Color, specular: Color, shininess: f32) -> Self {
        Self { diffuse, specular, shininess, texture: None, 
            is_dielectric: false,
            ior: 1.0,
            absorption: Vec3::ZERO,
            dispersion: 0.0,
        }
    }

    pub fn new_textured(diffuse: Color, specular: Color, shininess: f32, texture: Arc<Texture>,) -> Self {
        Self { diffuse, specular, shininess, texture: Some(texture), 
            is_dielectric: false,
            ior: 1.0,
            absorption: Vec3::ZERO,
            dispersion: 0.0,
        }
    }

    pub fn new_gemstone(ior: f32, absorption: Vec3, shininess: f32) -> Self {
        Self {
            diffuse: Vec3::ZERO,
            specular: Vec3::ONE,
            shininess,
            texture: None,
            is_dielectric: true,
            ior,
            absorption,
            dispersion: 0.0,
        }
    }

    pub fn with_dispersion(mut self, dispersion: f32) -> Self {
        self.dispersion = dispersion;
        self
    }

    pub fn diffuse_at(&self, uv: Vec2) -> Color {
        match &self.texture {
            Some(tex) => tex.sample(uv) * self.diffuse,
            None => self.diffuse,
        }
    }
}

/// Specular mirror reflection: R = I - 2(I . N)N
pub fn reflect(incident: Vec3, normal: Vec3) -> Vec3 {
    incident - 2.0 * incident.dot(normal) * normal
}

/// Snell's law refraction across an interface with relative index eta_ratio = n1 / n2.
/// Returns None when sin^2(theta_t) > 1.0 (Total Internal Reflection).
pub fn snell_refract(incident: Vec3, normal: Vec3, eta_ratio: f32) -> Option<Vec3> {
    let cos_i = (-incident).dot(normal).clamp(-1.0, 1.0);
    let sin2_t = eta_ratio * eta_ratio * (1.0 - cos_i * cos_i);

    // Total Internal Reflection (TIR)
    if sin2_t > 1.0 {
        return None;
    }

    let cos_t = (1.0 - sin2_t).sqrt();
    Some((eta_ratio * incident + (eta_ratio * cos_i - cos_t) * normal).normalize())
}

/// Schlick's approximation for dielectric Fresnel reflectance at angle cos_theta.
pub fn fresnel_schlick(cos_theta: f32, n1: f32, n2: f32) -> f32 {
    let r0 = ((n1 - n2) / (n1 + n2)).powi(2);
    r0 + (1.0 - r0) * (1.0 - cos_theta.clamp(0.0, 1.0)).powi(5)
}

/// Beer-Lambert volume absorption: T = exp(-sigma * distance)
pub fn beer_lambert_absorption(absorption: Vec3, distance: f32) -> Vec3 {
    Vec3::new(
        (-absorption.x * distance).exp(),
        (-absorption.y * distance).exp(),
        (-absorption.z * distance).exp(),
    )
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