# CS 116A Final Project: Physically Based Rendering of Faceted Gemstones in Rust

A Whitted-style recursive ray tracer written in Rust (`glam`, `image`) that procedurally generates flat-faceted gemstones and simulates dielectric refraction, Fresnel reflection, total internal reflection (TIR), Beer-Lambert volume absorption, and chromatic dispersion ("fire").

## Building and Running

Ensure Rust (`cargo`) is installed, then clone and run in release mode from the root (ray) directory:

```bash
# Render the 4-gemstone hero scene (outputs render_sonic_gemstones_hero.png)
cargo run --release
```
- Rust install: https://rust-lang.org/tools/install/
- Cargo install: https://doc.rust-lang.org/cargo/getting-started/installation.html

## Gemstone Relevant Files (in src folder)
- gemstone.rs
- material.rs
- main.rs
- render.rs

Also, renders are in GemstoneRenders and poster is "Isaac Kim - Final Project Poster.pdf"

## Demo video
https://drive.google.com/file/d/10mNa-Q-e3y_3BciulKvh5ABGPhZNHQ4e/view?usp=drive_link

## Lectures
- CS 116A Lecture 10: Refraction

## References
[1] T. Whitted, "An improved illumination model for shaded display," Communications of the ACM, vol. 23, no. 6, pp. 343–349, 1980.
[2] C. Schlick, "An inexpensive BRDF model for physically-based rendering," Computer Graphics Forum, vol. 13, no. 3, pp. 233–246, 1994.
[3] S. Guy and C. Soler, "Graphics gems revisited: fast and physically-based rendering of gemstones," ACM Transactions on Graphics, vol. 23, no. 3, pp. 231–238, 2004.
[4] X. Sun, F. D. Fracchia, M. S. Drew, and T. W. Calvert, "Rendering diamonds," Proceedings of the Western Computer Graphics Symposium, 2000.
[5] S. W. Thomas, "Dispersive refraction in ray tracing," The Visual Computer, vol. 2, no. 1, pp. 3–8, 1986.
