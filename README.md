# CS 116A Final Project: Physically Based Rendering of Faceted Gemstones in Rust

A Whitted-style recursive ray tracer written in Rust (`glam`, `image`) that procedurally generates flat-faceted gemstones and simulates dielectric refraction, Fresnel reflection, total internal reflection (TIR), Beer-Lambert volume absorption, and chromatic dispersion ("fire").

## Building and Running

Ensure Rust (`cargo`) is installed (https://doc.rust-lang.org/cargo/getting-started/installation.html), then clone and run in release mode from the root (ray) directory:

```bash
# Render the 4-gemstone hero scene (outputs render_sonic_gemstones_hero.png)
cargo run --release
```

## Demo video
https://drive.google.com/file/d/10mNa-Q-e3y_3BciulKvh5ABGPhZNHQ4e/view?usp=drive_link
