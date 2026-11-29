use glam::{Mat4, Vec3};
use std::fmt;
// use std::f32::consts::FRAC_PI_2;

pub struct Ray {
    origin: Vec3,
    direction: Vec3,
}

impl Ray {
    pub const fn new(origin: Vec3, direction: Vec3) -> Self{
        Self {origin, direction}
    }

    pub fn get_origin(&self) -> Vec3{
        self.origin
    }

    pub fn get_direction(&self) -> Vec3{
        self.direction
    }

    pub fn evaluate_point(&self, t: f32) -> Vec3{
        self.origin + t * self.direction
    }

    pub fn transform(&self, matrix: Mat4) -> Self{
        Self {
            origin: matrix.transform_point3(self.origin),
            direction: matrix.transform_vector3(self.direction),
        }
    }
}

impl fmt::Display for Ray {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Origin: {}, Direction: {}", self.origin, self.direction)
    }
}

pub fn test(){
    let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(2.0, 3.0, 0.0));
    println!("{}", ray);
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_RAY: Ray = Ray{origin: Vec3::new(1.0, 2.0, 3.0), direction: Vec3::new(2.0, 3.0, 0.0)};

    #[test]
    fn test_new() {
        let new_ray: Ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(2.0, 3.0, 0.0));
        assert_eq!(new_ray.origin, TEST_RAY.origin);
        assert_eq!(new_ray.direction, TEST_RAY.direction);
    }

    #[test]
    fn test_get_origin() {
        assert_eq!(TEST_RAY.get_origin(), Vec3::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn test_get_direction(){
        assert_eq!(TEST_RAY.get_direction(), Vec3::new(2.0, 3.0, 0.0));
    }

    #[test]
    fn test_evaluate_point(){
        assert_eq!(TEST_RAY.evaluate_point(2.0), Vec3::new(5.0, 8.0, 3.0));
    }

    #[test]
    fn test_transform_scaling(){
        let test_matrix = Mat4::from_scale(Vec3::new(2.0, 3.0, 4.0));
        let transformed_ray = TEST_RAY.transform(test_matrix);

        assert_eq!(transformed_ray.origin, Vec3::new(2.0, 6.0, 12.0));
        assert_eq!(transformed_ray.direction, Vec3::new(4.0, 9.0, 0.0));
    }

    #[test]
    fn test_transform_rotation(){
        let test_matrix = Mat4::from_rotation_y(FRAC_PI_2); // 90 degrees
        let transformed_ray = TEST_RAY.transform(test_matrix);

        assert_eq!(transformed_ray.origin.round(), Vec3::new(3.0, 2.0, -1.0));
        assert_eq!(transformed_ray.direction.round(), Vec3::new(0.0, 3.0, -2.0));
    }

    #[test]
    fn test_transform_translation(){
        let test_matrix = Mat4::from_translation(Vec3::new(2.0, 3.0, 4.0));
        let transformed_ray = TEST_RAY.transform(test_matrix);

        assert_eq!(transformed_ray.origin, Vec3::new(3.0, 5.0, 7.0));
        assert_eq!(transformed_ray.direction, Vec3::new(2.0, 3.0, 0.0));
    }

    #[test]
    fn test_full_transform(){
        let s = Mat4::from_scale(Vec3::new(2.0, 3.0, 4.0));
        let r = Mat4::from_rotation_y(FRAC_PI_2); // 90 degrees
        let t = Mat4::from_translation(Vec3::new(2.0, 3.0, 4.0));
        let test_matrix = t * r * s;
        let transformed_ray = TEST_RAY.transform(test_matrix);

        assert_eq!(transformed_ray.origin.round(), Vec3::new(14.0, 9.0, 2.0));
        assert_eq!(transformed_ray.direction.round(), Vec3::new(0.0, 9.0, -4.0));
    }

    #[test]
    fn test_display(){
        assert_eq!(format!("{TEST_RAY}"), "Origin: [1, 2, 3], Direction: [2, 3, 0]");
    }
}