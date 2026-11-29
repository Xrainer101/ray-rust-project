use glam::{Vec3};
use crate::ray::Ray; // ray.rs

pub struct Camera {
    origin: Vec3,       // eye position in world space
    u: Vec3,            // unit "right" vector
    v: Vec3,            // unit "up" vector
    w: Vec3,            // unit "backward" -- the camera looks down -w

    
    horizontal: Vec3,    // viewplane width vector
    vertical: Vec3,      // viewplane height vector
    lower_left: Vec3,    // vector of lower left corner of screen
}

impl Camera {
    pub fn new(eye: Vec3, target: Vec3, up: Vec3, vfov_deg: f32, aspect: f32) -> Self {
        let theta = vfov_deg.to_radians();
        let h = (theta * 0.5).tan();
        let viewport_h = 2.0 * h;               // view-plane height at d = 1
        let viewport_w = aspect * viewport_h;   // and its width

        // orthonormal basis (right-handed; the camera looks down -w)
        let w = (eye - target).normalize(); // backward
        let u = up.cross(w).normalize();    // right
        let v = w.cross(u);                 // true up (already unit)

        let horizontal = viewport_w * u;
        let vertical = viewport_h * v;
        let lower_left = eye - horizontal * 0.5 - vertical * 0.5 - w;

        Self {origin: eye, u, v, w, horizontal, vertical, lower_left}
    }

    pub fn ray(&self, s: f32, t: f32) -> Ray{
        // point on the viewport this pixel looks through
        let p = self.lower_left + s * self.horizontal + t * self.vertical;

        // perspective: every ray leaves the eye
        Ray::new(self.origin, p - self.origin)
        //      origin          direction (not normalized)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_camera_ray() {
        let eye = Vec3::new(0.0, 0.0, 0.0);
        let target = Vec3::new(0.0, 0.0, -1.0);
        let vup = Vec3::Y;
        let camera = Camera::new(eye, target, vup, 90.0, 1.0);

        let ray = camera.ray(0.5, 0.5); // Center of the screen

        assert_eq!(ray.get_origin(), eye); // Ray origin matches eye

        // Ray goes straight down camera's view
        assert!(ray.get_direction().z < 0.0);
        assert_eq!(ray.get_direction().x, 0.0);
        assert_eq!(ray.get_direction().y, 0.0);
    }
}