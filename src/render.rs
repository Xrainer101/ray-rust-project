use crate::ray::Ray;
use crate::film::{Film, Color};
use crate::shape::{Shape, HitRecord};
use crate::camera::Camera;
use crate::material::shade_pixel;
use crate::light::Light;
use glam::Vec3;

pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<Light>,
}

impl Scene {
    pub fn new() -> Self {
        Self {
            shapes: Vec::new(),
            lights: Vec::new(),
        }
    }

    pub fn add_shape(&mut self, shape: Box<dyn Shape>) {
        self.shapes.push(shape);
    }

    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

    pub fn nearest_hit(&self, ray: &Ray) -> Option<HitRecord> {
        let mut nearest_hit: Option<HitRecord> = None;
        let mut closest_t = f32::INFINITY;
        
        for shape in &self.shapes {
            if let Some(hit) = shape.hit(ray, 0.001, closest_t) {
                closest_t = hit.t;
                nearest_hit = Some(hit);
            }
        }

        nearest_hit
    }
}

pub fn pixel_to_uv(x: u32, y: u32, width: u32, height: u32) -> (f32, f32) {
    let s = (x as f32 + 0.5) / width as f32;
    let t = ((height - 1 - y) as f32 + 0.5) / height as f32;
    (s, t)
}

pub fn shade(hit: &HitRecord, scene: &Scene, ray: &Ray) -> Color {
    let view_dir = (ray.get_origin() - hit.p).normalize();
    
    // Add ambient light using textured diffuse color
    let mut final_color = hit.material.diffuse_at(hit.uv) * 0.1;

    // Loop through all lights in the scene
    for light in &scene.lights {
        let light_dir = (light.position - hit.p).normalize();
        let light_distance = (light.position - hit.p).length();

        let shadow_ray = Ray::new(hit.p, light_dir);
        
        let mut in_shadow = false;
        if let Some(shadow_hit) = scene.nearest_hit(&shadow_ray) {
            if shadow_hit.t < light_distance {
                in_shadow = true;
            }
        }

        // Add current light to final color
        final_color += shade_pixel(
            &hit.material,
            hit.uv,
            hit.normal,
            light_dir,
            view_dir,
            light.color,
            light.intensity,
            in_shadow
        );
    }

    // Clamp
    final_color.clamp(Vec3::ZERO, Vec3::ONE)
}

pub fn render(camera: &Camera, scene: &Scene, width: u32, height: u32, background: Color) -> Film {
    let mut film = Film::new(width, height);

    for y in 0..height {
        for x in 0..width {
            let (s, t) = pixel_to_uv(x, y, width, height);
            let ray = camera.ray(s, t);

            let color = match scene.nearest_hit(&ray) {
                Some(hit) => shade(&hit, &scene, &ray),
                None => background,
            };

            film.set_pixel(x, y, color);
        }
    }

    film
}