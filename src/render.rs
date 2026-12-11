use crate::ray::Ray;
use crate::film::{Film, Color};
use crate::shape::{Shape, HitRecord};
use crate::camera::Camera;
use crate::material::{
    shade_pixel, reflect, snell_refract, fresnel_schlick, beer_lambert_absorption,
};
use crate::light::Light;
use glam::Vec3;

const RAY_EPSILON: f32 = 1e-4;
const MAX_BOUNCE_DEPTH: u32 = 16;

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

/// High-contrast studio environment
fn studio_environment(dir: Vec3, base_bg: Color, depth: u32) -> Color {
    let d = dir.normalize();

    // Moody dark-slate studio gradient
    let up = d.y.clamp(0.0, 1.0);
    let mut env = base_bg + Vec3::new(0.06, 0.07, 0.09).lerp(Vec3::new(0.24, 0.27, 0.33), up.powf(1.2));

    // Only illuminate bounced/refracted rays
    if depth > 0 {
        // Overhead studio softbox strip
        if d.y > 0.68 && d.x.abs() < 0.48 && d.z.abs() < 0.42 {
            env += Vec3::splat(1.85);
        }

        // Upper-right key softbox panel
        let right_box = Vec3::new(0.65, 0.58, 0.48).normalize();
        if d.dot(right_box) > 0.91 {
            env += Vec3::new(2.1, 2.05, 1.95);
        }

        // Upper-left cool fill strip
        let left_box = Vec3::new(-0.72, 0.52, 0.45).normalize();
        if d.dot(left_box) > 0.92 {
            env += Vec3::new(1.5, 1.65, 1.9);
        }

        // Back-top rim strip to ignite pavilion total internal reflection
        let rim_box = Vec3::new(0.0, 0.72, -0.69).normalize();
        if d.dot(rim_box) > 0.93 {
            env += Vec3::splat(1.75);
        }
    }

    env
}

pub fn shade_opaque(hit: &HitRecord, scene: &Scene, unit_dir: Vec3) -> Color {
    let view_dir = -unit_dir;
    let mut final_color = hit.material.diffuse_at(hit.uv) * 0.1;

    for light in &scene.lights {
        let to_light = light.position - hit.p;
        let light_distance = to_light.length();
        let light_dir = to_light / light_distance;

        // Offset shadow ray along surface normal to prevent shadow acne
        let shadow_ray = Ray::new(hit.p + hit.normal * RAY_EPSILON, light_dir);

        // Compute shadow occlusion; dielectric gemstones transmit colored light (pseudo-caustics)
        let mut light_filter = Vec3::ONE;
        if let Some(shadow_hit) = scene.nearest_hit(&shadow_ray) {
            if shadow_hit.t < light_distance {
                if shadow_hit.material.is_dielectric {
                    let body_tint = beer_lambert_absorption(shadow_hit.material.absorption, 0.42);
                    // Brighter focused core where light enters nearly perpendicular to a facet
                    let focus = shadow_hit.normal.dot(light_dir).abs().powi(2);
                    light_filter = body_tint * (0.45 + 0.85 * focus);
                } else {
                    light_filter = Vec3::ZERO;
                }
            }
        }

        if light_filter != Vec3::ZERO {
            final_color += light_filter * shade_pixel(
                &hit.material,
                hit.uv,
                hit.normal,
                light_dir,
                view_dir,
                light.color,
                light.intensity,
                false,
            );
        }
    }

    final_color
}

pub fn trace_ray(ray: &Ray, scene: &Scene, background: Color, depth: u32, channel: Option<usize>, weight: f32) -> Color {
    if depth >= MAX_BOUNCE_DEPTH || weight < 0.01 {
        return Vec3::ZERO;
    }

    let hit = match scene.nearest_hit(ray) {
        Some(h) => h,
        None => return studio_environment(ray.get_direction(), background, depth),
    };

    let unit_dir = ray.get_direction().normalize();

    if !hit.material.is_dielectric {
        let mut color = shade_opaque(&hit, scene, unit_dir);

        // Subtle Fresnel floor reflection so gemstones reflect softly on the studio surface
        if depth == 0 && hit.material.specular.length_squared() > 0.0 {
            let cos_v = (-unit_dir).dot(hit.normal).clamp(0.0, 1.0);
            let f_floor = 0.03 + 0.14 * (1.0 - cos_v).powi(5);
            let refl_dir = reflect(unit_dir, hit.normal).normalize();
            let refl_ray = Ray::new(hit.p + hit.normal * RAY_EPSILON, refl_dir);
            color += f_floor * trace_ray(&refl_ray, scene, background, depth + 1, Some(1), weight * f_floor);
        }

        return color;
    }

    // Spectral Dispersion Split
    // Split into Red (0), Green (1), and Blue (2) rays once on the primary dielectric hit
    if channel.is_none() && hit.material.dispersion > 0.0 {
        let r = trace_ray(ray, scene, background, depth, Some(0), weight).x;
        let g = trace_ray(ray, scene, background, depth, Some(1), weight).y;
        let b = trace_ray(ray, scene, background, depth, Some(2), weight).z;
        return Vec3::new(r, g, b);
    }

    // Wavelength-dependent index of refraction: n(red) < n(green) < n(blue)
    let effective_ior = match channel {
        Some(0) => hit.material.ior - hit.material.dispersion,
        Some(1) => hit.material.ior,
        Some(2) => hit.material.ior + hit.material.dispersion,
        _ => hit.material.ior,
    };

    // --- Dielectric / Gemstone Shading ---
    // Determine whether the ray is entering from air or hitting a back face from inside
    let entering = unit_dir.dot(hit.normal) < 0.0;
    let (outward_normal, n1, n2) = if entering {
        (hit.normal, 1.0, hit.material.ior)
    } else {
        (-hit.normal, hit.material.ior, 1.0)
    };

    // If the ray traveled inside the stone, compute Beer-Lambert transmittance over path length
    let transmittance = if entering {
        Vec3::ONE
    } else {
        let segment_distance = (hit.p - ray.get_origin()).length();
        beer_lambert_absorption(hit.material.absorption, segment_distance)
    };

    let eta_ratio = n1 / n2;
    let cos_theta = (-unit_dir).dot(outward_normal).clamp(0.0, 1.0);

    // Direct specular glint from point lights on the outer crown/girdle facets
    let mut direct_glint = Vec3::ZERO;
    if entering {
        let f_view = fresnel_schlick(cos_theta, n1, n2);
        for light in &scene.lights {
            let to_light = light.position - hit.p;
            let light_dist = to_light.length();
            let light_dir = to_light / light_dist;
            let n_dot_l = outward_normal.dot(light_dir);
            if n_dot_l > 0.0 {
                let shadow_ray = Ray::new(hit.p + outward_normal * RAY_EPSILON, light_dir);
                let occluded = scene
                    .nearest_hit(&shadow_ray)
                    .map_or(false, |sh| sh.t < light_dist);
                if !occluded {
                    let half_vec = (light_dir - unit_dir).normalize();
                    let spec = outward_normal
                        .dot(half_vec)
                        .max(0.0)
                        .powf(hit.material.shininess);
                    direct_glint += light.color * light.intensity * spec * f_view;
                }
            }
        }
    }

    // Reflected ray (offset along outward_normal so it stays on the incident side)
    let refl_dir = reflect(unit_dir, outward_normal).normalize();
    let refl_ray = Ray::new(hit.p + outward_normal * RAY_EPSILON, refl_dir);

    // Check Snell's law vs Total Internal Reflection (TIR)
    let radiance = match snell_refract(unit_dir, outward_normal, eta_ratio) {
        None => {
            // 100% Total Internal Reflection
            trace_ray(&refl_ray, scene, background, depth + 1, channel, weight)
        }
        Some(refr_dir) => {
            let kr = fresnel_schlick(cos_theta, n1, n2);
            let kt = 1.0 - kr;

            // Refracted ray crosses the interface: offset opposite to outward_normal
            let refr_ray = Ray::new(hit.p - outward_normal * RAY_EPSILON, refr_dir);
            let refl_weight = weight * kr;
            let refr_weight = weight * kt;

            let refl_color = if refl_weight >= 0.01 {
                trace_ray(&refl_ray, scene, background, depth + 1, channel, refl_weight)
            } else {
                Vec3::ZERO
            };

            let refr_color = if refr_weight >= 0.01 {
                trace_ray(&refr_ray, scene, background, depth + 1, channel, refr_weight)
            } else {
                Vec3::ZERO
            };

            direct_glint + kr * refl_color + kt * refr_color
        }
    };

    transmittance * radiance
}

/// Deterministic subpixel jitter for anti-aliasing (zero external dependencies)
fn subpixel_jitter(x: u32, y: u32, sample: u32) -> (f32, f32) {
    let mut h = x
        .wrapping_mul(374761393)
        .wrapping_add(y.wrapping_mul(668265263))
        .wrapping_add(sample.wrapping_mul(2246822519));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    let jx = ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65536.0;

    h = h.wrapping_mul(1664525).wrapping_add(1013904223);
    let jy = ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65536.0;
    (jx, jy)
}

pub fn render(
    camera: &Camera,
    scene: &Scene,
    width: u32,
    height: u32,
    background: Color,
    samples_per_pixel: u32,
) -> Film {
    let mut film = Film::new(width, height);
    let spp = samples_per_pixel.max(1);

    for y in 0..height {
        for x in 0..width {
            let mut accum = Vec3::ZERO;

            for s in 0..spp {
                let (jx, jy) = if spp == 1 {
                    (0.5, 0.5)
                } else {
                    subpixel_jitter(x, y, s)
                };

                let u = (x as f32 + jx) / width as f32;
                let v = ((height - 1 - y) as f32 + jy) / height as f32;
                let ray = camera.ray(u, v);

                accum += trace_ray(&ray, scene, background, 0, None, 1.0);
            }

            let avg = (accum / spp as f32).clamp(Vec3::ZERO, Vec3::ONE);
            film.set_pixel(x, y, avg);
        }
    }

    film
}

// pub fn render(camera: &Camera, scene: &Scene, width: u32, height: u32, background: Color) -> Film {
//     let mut film = Film::new(width, height);

//     for y in 0..height {
//         for x in 0..width {
//             let (s, t) = pixel_to_uv(x, y, width, height);
//             let ray = camera.ray(s, t);

//             let color = match scene.nearest_hit(&ray) {
//                 Some(hit) => shade(&hit, &scene, &ray),
//                 None => background,
//             };

//             film.set_pixel(x, y, color);
//         }
//     }

//     film
// }