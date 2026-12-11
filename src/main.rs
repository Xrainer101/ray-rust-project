mod ray;
mod camera;
mod film;
mod sphere;
mod render;
mod shape;
mod plane;
mod material;
mod light;
mod texture;
mod gemstone;

use camera::Camera;
use sphere::Sphere;
use render::{Scene, render};
use glam::{Quat, Vec3, Mat4};
// use crate::shape::Shape;
use crate::plane::Plane;
use material::Material;
use light::Light;
mod polymesh;
use crate::polymesh::{PolyMesh, create_test_pyramid, create_test_sphere};
use std::f32::consts::FRAC_PI_4; // 45 degrees
use std::sync::Arc;
use texture::Texture;
use crate::gemstone::{
    RoundBrilliantParams, create_round_brilliant,
    HexagonalTabletParams, create_hexagonal_tablet,
    SolEmeraldTabletParams, create_sol_emerald_tablet,
    PhantomRubyParams, create_phantom_ruby,
};
use std::time::Instant;

fn main() {
    let mut scene = Scene::new();
    // scene.add_sphere(Sphere::new(Vec3::new(0.0, 0.0, -2.0), 0.5, Vec3::new(1.0, 0.2, 0.2))); // Red (Back)
    // scene.add_sphere(Sphere::new(Vec3::new(-0.2, 0.1, -1.5), 0.4, Vec3::new(0.2, 1.0, 0.2))); // Green (Middle)
    // scene.add_sphere(Sphere::new(Vec3::new(0.2, -0.1, -1.0), 0.3, Vec3::new(0.2, 0.2, 1.0))); // Blue (Front)

    // // Standard shiny material for Blinn-Phong
    // let red_mat = Material::new(Vec3::new(1.0, 0.2, 0.2), Vec3::ONE, 32.0);
    // let green_mat = Material::new(Vec3::new(0.2, 1.0, 0.2), Vec3::ONE, 32.0);
    // let blue_mat = Material::new(Vec3::new(0.2, 0.2, 1.0), Vec3::ONE, 32.0);
    // let yellow_mat = Material::new(Vec3::new(1.0, 1.0, 0.0), Vec3::ONE, 32.0);

    // // Matte material for Lambertian
    // let red_mat = Material::new(Vec3::new(1.0, 0.2, 0.2), Vec3::ZERO, 1.0);
    // let green_mat = Material::new(Vec3::new(0.2, 1.0, 0.2), Vec3::ZERO, 1.0);
    // let blue_mat = Material::new(Vec3::new(0.2, 0.2, 1.0), Vec3::ZERO, 1.0);
    // let yellow_mat = Material::new(Vec3::new(1.0, 1.0, 0.0), Vec3::ZERO, 1.0);

    // // Varying red shiny materials for 4th image. They still have their colored names for coding convenience
    // let red_mat = Material::new(Vec3::new(1.0, 0.2, 0.2), Vec3::ONE, 32.0);
    // let green_mat = Material::new(Vec3::new(1.0, 0.2, 0.2), Vec3::ONE, 16.0);
    // let blue_mat = Material::new(Vec3::new(1.0, 0.2, 0.2), Vec3::ONE, 8.0);
    // let yellow_mat = Material::new(Vec3::new(1.0, 0.2, 0.2), Vec3::ONE, 4.0);
    
    // // Matte floor material
    // let floor_mat = Material::new(Vec3::new(0.5, 0.5, 0.5), Vec3::ZERO, 1.0);

    // // red sphere
    // let red_transform = Mat4::from_scale_rotation_translation(
    //     Vec3::splat(0.5),
    //     glam::Quat::IDENTITY,
    //     Vec3::new(1.0, 0.0, -2.0)
    // );
    // scene.add_shape(Box::new(Sphere::new(red_transform, red_mat)));

    // // green sphere
    // let green_transform = Mat4::from_scale_rotation_translation(
    //     Vec3::splat(0.4),
    //     glam::Quat::IDENTITY,
    //     Vec3::new(0.2, 0.2, -1.5)
    // );
    // scene.add_shape(Box::new(Sphere::new(green_transform, green_mat)));

    // // blue sphere
    // let blue_transform = Mat4::from_scale_rotation_translation(
    //     Vec3::splat(0.3),
    //     glam::Quat::IDENTITY,
    //     Vec3::new(-0.2, -0.1, -1.0)
    // );
    // scene.add_shape(Box::new(Sphere::new(blue_transform, blue_mat)));

    // // yellow sphere
    // let yellow_transform = Mat4::from_scale_rotation_translation(
    //     Vec3::splat(0.6),
    //     glam::Quat::IDENTITY,
    //     Vec3::new(-2.0, 0.0, -1.5)
    // );
    // scene.add_shape(Box::new(Sphere::new(yellow_transform, yellow_mat)));

    // let pyr_mat = Material::new(Vec3::new(0.8, 0.8, 0.8), Vec3::ONE, 32.0); // Shiny gray

    // // pyramid 45-degree rotation
    // let pyr_transform = Mat4::from_scale_rotation_translation(
    //     Vec3::splat(1.0),
    //     glam::Quat::from_rotation_y(FRAC_PI_4),
    //     Vec3::new(0.0, -0.4, -1.5)
    // );

    // // pyramid
    // let pyramid = create_test_pyramid(pyr_transform, pyr_mat);
    // scene.add_shape(Box::new(pyramid));

    // // sphere transform
    // let sph_transform = Mat4::from_scale_rotation_translation(
    //     Vec3::splat(1.0),
    //     glam::Quat::IDENTITY,
    //     Vec3::new(0.0, 0.0, -1.5)
    // );

    // // sphere
    // let sphere_mesh = create_test_sphere(sph_transform, pyr_mat, 16, 16);
    // scene.add_shape(Box::new(sphere_mesh));

    // // obj transform
    // let obj_transform = Mat4::from_scale_rotation_translation(
    //     Vec3::splat(0.015),
    //     glam::Quat::IDENTITY,
    //     Vec3::new(0.0, -0.5, -1.5)
    // );

    // // obj file
    // let custom_mesh = polymesh::load_obj("cross.obj", obj_transform, pyr_mat);
    // scene.add_shape(Box::new(custom_mesh));

    // // vase transform
    // let obj_transform = Mat4::from_scale_rotation_translation(
    //     Vec3::splat(1.0),
    //     glam::Quat::IDENTITY,
    //     Vec3::new(0.0, -0.5, -1.5)
    // );

    // // vase file
    // let custom_mesh = polymesh::load_obj("vase.obj", obj_transform, pyr_mat);
    // scene.add_shape(Box::new(custom_mesh));

    // floor plane
    let floor_mat = Material::new(
        Vec3::new(0.42, 0.44, 0.48),
        Vec3::splat(0.15),
        32.0,
    );
    let floor_transform = Mat4::from_translation(Vec3::new(0.0, -0.5, 0.0));
    scene.add_shape(Box::new(Plane::new(floor_transform, floor_mat)));

    // // Add 4 lights
    // scene.add_light(Light::new(
    //     Vec3::new(5.0, 10.0, 5.0),
    //     Vec3::ONE,
    //     0.6
    // )); // White light (behind and right)

    // scene.add_light(Light::new(
    //     Vec3::new(5.0, 10.0, -5.0),
    //     Vec3::ONE,
    //     0.6
    // )); // White light (behind and left)

    // scene.add_light(Light::new(
    //     Vec3::new(0.0, 5.0, -5.0),
    //     Vec3::new(1.0, 1.0, 0.0),
    //     0.3
    // )); // Yellow fill light (right)


    // scene.add_light(Light::new(
    //     Vec3::new(-5.0, 5.0, -5.0),
    //     Vec3::new(0.8, 0.8, 1.0),
    //     1.0
    // )); // Blue back light (forward and left)

    // Sunset lights
    // scene.add_light(Light::new(
    //     Vec3::new(8.0, 2.0, 8.0),
    //     Vec3::new(1.0, 0.4, 0.0),
    //     1.0            
    // ));

    // scene.add_light(Light::new(
    //     Vec3::new(-8.0, 1.5, -3.0),
    //     Vec3::new(0.8, 0.8, 1.0),
    //     0.6
    // ));

    // // ------ Earth rendering ------
    // // Load Earth texture and create Earth sphere
    // let earth_tex = Arc::new(
    //     Texture::load("earth-map.jpg").expect("Failed to load earth-map.jpg")
    // );
    // let earth_mat = Material::new_textured(
    //     Vec3::ONE,          // White base color
    //     Vec3::splat(0.15),  // Small specular highlight for ocean
    //     16.0,
    //     earth_tex,
    // );

    // // Tilt 23.5 deg on Z and rotate on Y to frame North & South America
    // let earth_rot = Quat::from_rotation_z(23.5_f32.to_radians())
    //     * Quat::from_rotation_y(1.4);
    // let earth_transform = Mat4::from_scale_rotation_translation(
    //     Vec3::splat(1.0),
    //     earth_rot,
    //     Vec3::new(-0.35, 0.0, -1.5), // Slightly left of center like the example render
    // );
    // scene.add_shape(Box::new(Sphere::new(earth_transform, earth_mat)));

    // // Starfield: a few hundred small bright spheres behind the Earth
    // // Simple deterministic pseudo-random generator
    // let mut seed: u32 = 116_2026;
    // let mut next_f32 = || -> f32 {
    //     seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    //     (seed as f32) / (u32::MAX as f32)
    // };

    // for _ in 0..350 {
    //     let x = (next_f32() - 0.5) * 45.0;
    //     let y = (next_f32() - 0.5) * 32.0;
    //     let z = -20.0 - next_f32() * 25.0; // Behind the Earth
    //     let radius = 0.03 + next_f32() * 0.05;

    //     // Slight color variation (white, warm yellow, cool blue) scaled by 10.0 for full ambient brightness
    //     let tint = match (next_f32() * 5.0) as u32 {
    //         0 => Vec3::new(1.0, 0.92, 0.75),
    //         1 => Vec3::new(0.8, 0.9, 1.0),
    //         _ => Vec3::ONE,
    //     };
    //     let star_mat = Material::new(tint * 10.0, Vec3::ZERO, 1.0);
    //     let star_transform = Mat4::from_scale_rotation_translation(
    //         Vec3::splat(radius),
    //         Quat::IDENTITY,
    //         Vec3::new(x, y, z),
    //     );
    //     scene.add_shape(Box::new(Sphere::new(star_transform, star_mat)));
    // }

    // // Single point light (Sun) illuminating the left/front side of the Earth
    // scene.add_light(Light::new(
    //     Vec3::new(-8.0, 2.5, 4.0),
    //     Vec3::ONE,
    //     1.1,
    // ));

    // ----- Gemstones -----
    // let emerald_mat = Material::new(Vec3::new(0.15, 0.85, 0.35), Vec3::ONE, 64.0);

    // -- Time Stone (Far Left: Hexagonal Cut, Cyan, IOR 2.42) --
    let time_mat = Material::new_gemstone(
        2.42,
        Vec3::new(2.8, 0.35, 0.12),
        256.0,
    ).with_dispersion(0.055);
    let time_params = HexagonalTabletParams::default_time_stone(0.46);
    let time_rot = Quat::from_rotation_y(0.28) * Quat::from_rotation_x(0.75);
    let time_transform = Mat4::from_scale_rotation_translation(
        Vec3::ONE,
        time_rot,
        Vec3::new(-1.65, 0.0, -1.75),
    );
    scene.add_shape(Box::new(create_hexagonal_tablet(
        time_params,
        time_transform,
        time_mat,
    )));

    // -- Chaos Emerald (Center-Left: Round Brilliant Cut, Green, IOR 1.58) --
    let emerald_mat = Material::new_gemstone(
        1.58,
        Vec3::new(3.2, 0.25, 2.6),
        128.0,
    ).with_dispersion(0.042);
    let gem_params = RoundBrilliantParams::ideal_brilliant(0.58);

    // Tilt slightly toward the camera so both the crown table and pavilion facets are visible
    let gem_rot = Quat::from_rotation_x(0.35) * Quat::from_rotation_y(0.2);
    let gem_transform = Mat4::from_scale_rotation_translation(
        Vec3::ONE,
        gem_rot,
        Vec3::new(-0.5, -0.5 - gem_params.culet_y() + 0.03, -1.5),
    );
    scene.add_shape(Box::new(create_round_brilliant(
        gem_params,
        gem_transform,
        emerald_mat,
    )));

    // -- Phantom Ruby (Center-Right: Isometric Rhombohedron, Magenta-Pink, IOR 1.77) --
    let ruby_mat = Material::new_gemstone(
        1.77,
        Vec3::new(0.20, 2.8, 0.65),
        192.0,
    ).with_dispersion(0.048);
    let ruby_params = PhantomRubyParams::new(0.41);
    let ruby_rot = Quat::from_rotation_y(-0.14) * Quat::from_rotation_x(0.12);
    let ruby_transform = Mat4::from_scale_rotation_translation(
        Vec3::ONE,
        ruby_rot,
        Vec3::new(0.55, 0.0, -1.50),
    );
    scene.add_shape(Box::new(create_phantom_ruby(
        ruby_params,
        ruby_transform,
        ruby_mat,
    )));

    // -- Sol Emerald (Far Right: Rectangular Step-Cut, Fiery Red-Orange, IOR 1.77) --
    let sol_mat = Material::new_gemstone(
        1.77,
        Vec3::new(0.15, 1.55, 3.4),
        192.0,
    ).with_dispersion(0.048);
    let sol_params = SolEmeraldTabletParams::default_sol_emerald(0.88);
    let sol_rot = Quat::from_rotation_y(-0.28) * Quat::from_rotation_x(0.75);
    let sol_transform = Mat4::from_scale_rotation_translation(
        Vec3::ONE,
        sol_rot,
        Vec3::new(1.65, 0.0, -1.75),
    );
    scene.add_shape(Box::new(create_sol_emerald_tablet(
        sol_params,
        sol_transform,
        sol_mat,
    )));

    // --- Three Point Lighting ---
    // Key light (front-right-above)
    scene.add_light(Light::new(
        Vec3::new(3.5, 5.5, 3.5),
        Vec3::ONE,
        0.95,
    ));
    // Fill light (front-left-above)
    scene.add_light(Light::new(
        Vec3::new(-4.0, 4.0, 2.5),
        Vec3::new(0.95, 0.97, 1.0),
        0.65,
    ));
    // Rim light (behind-above)
    scene.add_light(Light::new(
        Vec3::new(0.0, 6.0, -4.5),
        Vec3::ONE,
        0.55,
    ));
    // scene.add_light(Light::new(Vec3::new(3.0, 5.0, 3.0), Vec3::ONE, 0.9));
    // scene.add_light(Light::new(Vec3::new(-4.0, 3.0, 2.0), Vec3::ONE, 0.5));

    // let background_color = Vec3::new(0.1, 0.1, 0.1); // Dark gray background
    let background_color = Vec3::ZERO; // Black
    let width = 1920;
    let height = 1080;
    let aspect = width as f32 / height as f32;

    // Front view
    let cam = Camera::new(
        Vec3::new(0.0, 0.0, 1.5),
        Vec3::new(0.0, 0.0, -1.5),
        Vec3::Y,
        55.0,
        aspect,
    );

    println!("Rendering Sonic Gemstones...");
    let samples_per_pixel = 24; // Use 1 for quick tests, 16-32 for final hero image
    let start = Instant::now();
    let film = render(&cam, &scene, width, height, background_color, samples_per_pixel);
    let elapsed = start.elapsed();
    film.save("render_sonic_gemstones_hero.png");
    println!("Saved png in {:.2?}", elapsed);

    // println!("Rendering gemstone...");
    // let film = render(&cam, &scene, width, height, background_color);
    // film.save("render_gemstone_noshade.png");

    // println!("Rendering Earth...");
    // let film = render(&cam, &scene, width, height, background_color);
    // film.save("render_earth.png");

    // println!("Rendering Vase...");
    // let film = render(&cam, &scene, width, height, background_color);
    // film.save("render_vase.png");
    
    // println!("Rendering Cross...");
    // let film = render(&cam, &scene, width, height, background_color);
    // film.save("render_cross.png");    

    // Front view
    // println!("Rendering Image 1 (Front View)...");
    // let cam1 = Camera::new(
    //     Vec3::new(0.0, 0.0, 1.0),
    //     Vec3::new(0.0, 0.0, -1.0),
    //     Vec3::Y,
    //     60.0,
    //     aspect,
    // );
    // let film1 = render(&cam1, &scene, width, height, background_color);
    // film1.save("render_front.png");

    // // Side view
    // println!("Rendering Image 2 (Side View)...");
    // let cam2 = Camera::new(
    //     Vec3::new(1.5, 0.5, 0.5),
    //     Vec3::new(0.0, 0.0, -1.5),
    //     Vec3::Y,
    //     60.0,
    //     aspect,
    // );
    // let film2 = render(&cam2, &scene, width, height, background_color);
    // film2.save("render_vase_side.png");

    // // Overhead view
    // println!("Rendering Image 3 (Overhead View)...");
    // let cam3 = Camera::new(
    //     Vec3::new(0.0, 2.0, 0.0),
    //     Vec3::new(0.0, 0.0, -1.5),
    //     Vec3::new(0.0, 0.0, -1.0),
    //     60.0,
    //     aspect,
    // );
    // let film3 = render(&cam3, &scene, width, height, background_color);
    // film3.save("render_vase_overhead.png");
}