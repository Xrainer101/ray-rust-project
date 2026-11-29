use glam::{Vec2, Vec3};
use image::RgbImage;
use std::path::Path;

pub struct Texture {
    w: usize,
    h: usize,
    texels: Vec<Vec3>, // row 0 = top of the image
}

impl Texture {
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, image::ImageError> {
        let img = image::open(path)?.to_rgb8();
        let (w, h) = (img.width() as usize, img.height() as usize);
        let texels = img
            .pixels()
            .map(|p| Vec3::new(p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0))
            .collect();

        Ok(Self { w, h, texels })
    }

    /// Procedural texture generator
    pub fn make_texture<F>(w: usize, h: usize, f: F) -> Self
    where
        F: Fn(f32, f32) -> Vec3,
    {
        let mut texels = Vec::with_capacity(w * h);
        for y in 0..h {
            let v = (y as f32 + 0.5) / h as f32;
            for x in 0..w {
                let u = (x as f32 + 0.5) / w as f32;
                texels.push(f(u, v));
            }
        }
        Self { w, h, texels }
    }

    fn texel(&self, x: i32, y: i32) -> Vec3 {
        let x = x.rem_euclid(self.w as i32) as usize; // REPEAT wrap, Wrap longitude seamlessly
        let y = y.clamp(0, self.h as i32 - 1) as usize; // rem_euclid: never negative, Clamp latitude at the poles
        self.texels[y * self.w + x]
    }

    pub fn sample_nearest(&self, uv: Vec2) -> Vec3 {
        self.texel(
            (uv.x * self.w as f32).floor() as i32,
            (uv.y * self.h as f32).floor() as i32,
        )
    }

    pub fn sample_bilinear(&self, uv: Vec2) -> Vec3 {
        let (x, y) = (uv.x * self.w as f32 - 0.5, uv.y * self.h as f32 - 0.5); // from texel centers
        let (s, t) = (x - x.floor(), y - y.floor());
        let (i, j) = (x.floor() as i32, y.floor() as i32);

        let top = self.texel(i, j).lerp(self.texel(i + 1, j), s);
        let bot = self.texel(i, j + 1).lerp(self.texel(i + 1, j + 1), s);
        top.lerp(bot, t)
    }

    pub fn sample(&self, uv: Vec2) -> Vec3 {
        if self.w == 0 || self.h == 0 { // Guard against empty 0x0 texture
            return Vec3::ONE;
        }
        self.sample_bilinear(uv)
    }
}