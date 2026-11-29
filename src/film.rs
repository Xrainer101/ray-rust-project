use glam::{Vec3};
use image::{Rgb, RgbImage};
// use std::path::Path;

pub type Color = Vec3;

pub struct Film {
    width: u32,         // horizontal resolution, in pixels
    height: u32,        // vertical resolution, in pixels
    pixels: Vec<Color>, // row-major; (0, 0) is the top-left pixel
}

impl Film {
    pub fn new(w: u32, h: u32) -> Self {
        let pixels = vec![Color::ZERO; (w * h) as usize];
        Self{width: w, height: h, pixels}
    }

    pub fn aspect(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    pub fn set_pixel (&mut self, x: u32, y: u32, c: Color) {
        if x < self.width && y < self.height {
            let index = (y * self.width + x) as usize;
            self.pixels[index] = c;
        }
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Color {
        if x < self.width && y < self.height {
            let index = (y * self.width + x) as usize;
            self.pixels[index]
        } else {
            Color::ZERO
        }
    }

    pub fn save(&self, path: &str) {
        /* quantize to 8-bot RGB, write PNG */
        let mut img = RgbImage::new(self.width, self.height);
        for (x, y, pixel) in img.enumerate_pixels_mut() {
            let index = (y * self.width + x) as usize;
            let c = self.pixels[index];

            // Tone-map to 8-bit
            let r = (c.x.clamp(0.0, 1.0) * 255.0) as u8;
            let g = (c.y.clamp(0.0, 1.0) * 255.0) as u8;
            let b = (c.z.clamp(0.0, 1.0) * 255.0) as u8;

            *pixel = Rgb([r, g, b]);
        }
        img.save(path).expect("Failed to save image file");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_film_aspect_and_save() {
        let film = Film::new(800, 600);
        assert!((film.aspect() - (800.0 / 600.0)).abs() < 1e-5);

        let path = "test_film.png";
        film.save(path);
        
        assert!(std::path::Path::new(path).exists());
        // let _ = std::fs::remove_file(path);
    }

    #[test]
    fn test_film_red() {
        let film = Film{width: 800, height: 600, pixels: vec![Vec3::new(1.0, 0.2, 0.2); (800 * 600) as usize]};
        assert!((film.aspect() - (800.0 / 600.0)).abs() < 1e-5);

        let path = "red_test_film.png";
        film.save(path);
        
        assert!(std::path::Path::new(path).exists());
        // let _ = std::fs::remove_file(path);
    }

    #[test]
    fn test_film_green() {
        let film = Film{width: 800, height: 600, pixels: vec![Vec3::new(0.2, 1.0, 0.2); (800 * 600) as usize]};
        assert!((film.aspect() - (800.0 / 600.0)).abs() < 1e-5);

        let path = "green_test_film.png";
        film.save(path);
        
        assert!(std::path::Path::new(path).exists());
        // let _ = std::fs::remove_file(path);
    }

    #[test]
    fn test_film_blue() {
        let film = Film{width: 800, height: 600, pixels: vec![Vec3::new(0.2, 0.2, 1.0); (800 * 600) as usize]};
        assert!((film.aspect() - (800.0 / 600.0)).abs() < 1e-5);

        let path = "blue_test_film.png";
        film.save(path);
        
        assert!(std::path::Path::new(path).exists());
        // let _ = std::fs::remove_file(path);
    }
}