use glam::{Quat, Mat4, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};
use crate::material::Material;
use crate::polymesh::PolyMesh;

/// Adds a single flat-shaded triangle with guaranteed outward counterclockwise winding,
/// skipping degenerate slivers so face normals never divide by zero.
fn push_flat_triangle(
    vertices: &[Vec3],
    normals: &mut Vec<Vec3>,
    triangles: &mut Vec<[(u32, u32); 3]>,
    i0: usize,
    i1: usize,
    i2: usize,
) {
    let p0 = vertices[i0];
    let p1 = vertices[i1];
    let p2 = vertices[i2];

    let cross = (p1 - p0).cross(p2 - p0);
    if cross.length() < 1e-7 {
        return; // Guard against degenerate triangles
    }

    // Because the round brilliant cut is convex around the origin,
    // the outward normal must point in the same hemisphere as the triangle's centroid.
    let centroid = (p0 + p1 + p2) / 3.0;
    let (v0, v1, v2, outward_cross) = if cross.dot(centroid) >= 0.0 {
        (i0 as u32, i1 as u32, i2 as u32, cross)
    } else {
        (i0 as u32, i2 as u32, i1 as u32, -cross)
    };

    let n_idx = normals.len() as u32;
    normals.push(outward_cross.normalize());
    triangles.push([(v0, n_idx), (v1, n_idx), (v2, n_idx)]);
}

/// Connects two closed N-gon vertex rings with strictly coplanar quad facets.
fn stitch_coplanar_ring(
    vertices: &[Vec3],
    normals: &mut Vec<Vec3>,
    triangles: &mut Vec<[(u32, u32); 3]>,
    ring_a_start: usize,
    ring_b_start: usize,
    n: usize,
) {
    for i in 0..n {
        let next = (i + 1) % n;
        let a0 = ring_a_start + i;
        let a1 = ring_a_start + next;
        let b0 = ring_b_start + i;
        let b1 = ring_b_start + next;

        push_flat_triangle(vertices, normals, triangles, a0, b0, b1);
        push_flat_triangle(vertices, normals, triangles, a0, b1, a1);
    }
}

// -- CHAOS EMERALD STUFF --
#[derive(Debug, Clone, Copy)]
pub struct RoundBrilliantParams {
    /// Outer radius at the girdle (e.g., 1.0)
    pub radius: f32,
    /// Ratio of table diameter to girdle diameter (e.g., 0.55)
    pub table_ratio: f32,
    /// Angle of crown bezel facets above the girdle plane in degrees (e.g., 34.5)
    pub crown_angle_deg: f32,
    /// Angle of pavilion main facets below the girdle plane in degrees (e.g., 40.75)
    pub pavilion_angle_deg: f32,
    /// Vertical height of the girdle band (e.g., 0.03)
    pub girdle_thickness: f32,
}

impl RoundBrilliantParams {
    /// Classic Tolkowsky ideal brilliant proportions
    pub fn ideal_brilliant(radius: f32) -> Self {
        Self {
            radius,
            table_ratio: 0.55,
            crown_angle_deg: 34.5,
            pavilion_angle_deg: 40.75,
            girdle_thickness: 0.03 * radius,
        }
    }

    /// Local Y coordinate of the bottom culet tip (useful for resting the stone on a floor)
    pub fn culet_y(&self) -> f32 {
        let y_girdle_bot = -0.5 * self.girdle_thickness;
        let pavilion_depth = self.radius * self.pavilion_angle_deg.to_radians().tan();
        y_girdle_bot - pavilion_depth
    }
}

pub fn create_round_brilliant(
    params: RoundBrilliantParams,
    transform: Mat4,
    material: Material,
) -> PolyMesh {
    let n_sectors = 8usize;
    let step_main = 2.0 * PI / (n_sectors as f32); // 45 degrees
    let half_step = 0.5 * step_main;               // 22.5 degrees

    let r_girdle = params.radius;
    let r_table = params.radius * params.table_ratio;

    let y_girdle_top = 0.5 * params.girdle_thickness;
    let y_girdle_bot = -0.5 * params.girdle_thickness;

    let crown_height = (r_girdle - r_table) * params.crown_angle_deg.to_radians().tan();
    let pavilion_depth = r_girdle * params.pavilion_angle_deg.to_radians().tan();

    let y_table = y_girdle_top + crown_height;
    let y_culet = y_girdle_bot - pavilion_depth;

    // Solve star ring height so the two triangles of each bezel kite are strictly coplanar
    let r_star = 0.5 * (r_table + r_girdle);
    let t_star = (r_star * half_step.cos() - r_table) / (r_girdle - r_table);
    let y_star = y_table + t_star * (y_girdle_top - y_table);

    // Solve lower-pavilion ring height so each pavilion main kite is strictly coplanar
    let r_pav = 0.5 * r_girdle;
    let t_pav = (r_pav * half_step.cos()) / r_girdle;
    let y_pav = y_culet + t_pav * (y_girdle_bot - y_culet);

    let mut vertices = Vec::with_capacity(57);
    let mut normals = Vec::with_capacity(110);
    let mut triangles = Vec::with_capacity(110);

    let ring_point = |r: f32, y: f32, angle: f32| -> Vec3 {
        Vec3::new(r * angle.cos(), y, -r * angle.sin())
    };

    // Table ring (0..8)
    let table_start = vertices.len();
    for i in 0..n_sectors {
        vertices.push(ring_point(r_table, y_table, i as f32 * step_main));
    }

    // Star ring (8..16, offset by 22.5 deg)
    let star_start = vertices.len();
    for i in 0..n_sectors {
        vertices.push(ring_point(r_star, y_star, (i as f32 + 0.5) * step_main));
    }

    // Upper girdle ring (16..32, 16 vertices at 22.5 deg steps)
    let g_top_start = vertices.len();
    for k in 0..(2 * n_sectors) {
        vertices.push(ring_point(r_girdle, y_girdle_top, k as f32 * half_step));
    }

    // Lower girdle ring (32..48, 16 vertices at 22.5 deg steps)
    let g_bot_start = vertices.len();
    for k in 0..(2 * n_sectors) {
        vertices.push(ring_point(r_girdle, y_girdle_bot, k as f32 * half_step));
    }

    // Lower-pavilion ring (48..56, offset by 22.5 deg)
    let pav_start = vertices.len();
    for i in 0..n_sectors {
        vertices.push(ring_point(r_pav, y_pav, (i as f32 + 0.5) * step_main));
    }

    // Culet apex (56)
    let culet_idx = vertices.len();
    vertices.push(Vec3::new(0.0, y_culet, 0.0));

    // --- Triangulate Table (6 triangles) ---
    for i in 1..(n_sectors - 1) {
        push_flat_triangle(
            &vertices,
            &mut normals,
            &mut triangles,
            table_start,
            table_start + i,
            table_start + i + 1,
        );
    }

    // --- Triangulate Crown (40 triangles) ---
    for i in 0..n_sectors {
        let next = (i + 1) % n_sectors;
        let prev = (i + n_sectors - 1) % n_sectors;

        let t_i = table_start + i;
        let t_next = table_start + next;
        let s_i = star_start + i;
        let s_prev = star_start + prev;

        let gt_even = g_top_start + 2 * i;
        let gt_odd = g_top_start + 2 * i + 1;
        let gt_next_even = g_top_start + ((2 * i + 2) % (2 * n_sectors));

        // Star facet
        push_flat_triangle(&vertices, &mut normals, &mut triangles, t_i, t_next, s_i);

        // Bezel kite (2 coplanar triangles)
        push_flat_triangle(&vertices, &mut normals, &mut triangles, t_i, s_i, gt_even);
        push_flat_triangle(&vertices, &mut normals, &mut triangles, t_i, gt_even, s_prev);

        // Upper girdle facets (2 triangles)
        push_flat_triangle(&vertices, &mut normals, &mut triangles, s_i, gt_odd, gt_even);
        push_flat_triangle(&vertices, &mut normals, &mut triangles, s_i, gt_next_even, gt_odd);
    }

    // --- Triangulate Girdle Band (32 triangles) ---
    let n_girdle = 2 * n_sectors;
    stitch_coplanar_ring(&vertices, &mut normals, &mut triangles, g_top_start, g_bot_start, n_girdle);

    // --- Triangulate Pavilion (32 triangles) ---
    for i in 0..n_sectors {
        let prev = (i + n_sectors - 1) % n_sectors;

        let p_i = pav_start + i;
        let p_prev = pav_start + prev;

        let gb_even = g_bot_start + 2 * i;
        let gb_odd = g_bot_start + 2 * i + 1;
        let gb_next_even = g_bot_start + ((2 * i + 2) % n_girdle);

        // Pavilion main kite (2 coplanar triangles)
        push_flat_triangle(&vertices, &mut normals, &mut triangles, gb_even, p_prev, culet_idx);
        push_flat_triangle(&vertices, &mut normals, &mut triangles, gb_even, culet_idx, p_i);

        // Lower girdle facets (2 triangles)
        push_flat_triangle(&vertices, &mut normals, &mut triangles, p_i, gb_even, gb_odd);
        push_flat_triangle(&vertices, &mut normals, &mut triangles, p_i, gb_odd, gb_next_even);
    }

    PolyMesh::new(vertices, normals, triangles, transform, material)
}

// -- TIME STONE STUFF --
pub struct HexagonalTabletParams {
    pub radius: f32,
    pub table_ratio: f32,
    pub bevel_height: f32,
    pub girdle_thickness: f32,
}

impl HexagonalTabletParams {
    pub fn default_time_stone(radius: f32) -> Self {
        Self {
            radius,
            table_ratio: 0.70,
            bevel_height: 0.14 * radius,
            girdle_thickness: 0.24 * radius,
        }
    }
}

pub fn create_hexagonal_tablet(
    params: HexagonalTabletParams,
    transform: Mat4,
    material: Material,
) -> PolyMesh {
    let n = 6usize;
    let step = 2.0 * PI / (n as f32);

    let r_girdle = params.radius;
    let r_table = params.radius * params.table_ratio;

    let half_total = 0.5 * (params.bevel_height + params.girdle_thickness);
    let y_back = -half_total;
    let y_girdle_top = y_back + params.girdle_thickness;
    let y_table = half_total;

    let mut vertices = Vec::with_capacity(n * 3);
    let mut normals = Vec::with_capacity(32);
    let mut triangles = Vec::with_capacity(32);

    // Flat top/bottom edges when stood upright
    let hex_point = |r: f32, y: f32, i: usize| -> Vec3 {
        let angle = (i as f32 + 0.5) * step;
        Vec3::new(r * angle.cos(), y, -r * angle.sin())
    };

    let r_top_table = vertices.len();
    for i in 0..n {
        vertices.push(hex_point(r_table, y_table, i));
    }

    let r_girdle_top = vertices.len();
    for i in 0..n {
        vertices.push(hex_point(r_girdle, y_girdle_top, i));
    }

    let r_flat_back = vertices.len();
    for i in 0..n {
        vertices.push(hex_point(r_girdle, y_back, i));
    }

    // Front hexagonal table (4 triangles)
    for i in 1..(n - 1) {
        push_flat_triangle(
            &vertices,
            &mut normals,
            &mut triangles,
            r_top_table,
            r_top_table + i,
            r_top_table + i + 1,
        );
    }

    // 6 beveled crown facets + 6 vertical girdle sides
    stitch_coplanar_ring(&vertices, &mut normals, &mut triangles, r_top_table, r_girdle_top, n);
    stitch_coplanar_ring(&vertices, &mut normals, &mut triangles, r_girdle_top, r_flat_back, n);

    // Flat hexagonal back cap (4 triangles, no culet)
    for i in 1..(n - 1) {
        push_flat_triangle(
            &vertices,
            &mut normals,
            &mut triangles,
            r_flat_back,
            r_flat_back + i + 1,
            r_flat_back + i,
        );
    }

    PolyMesh::new(vertices, normals, triangles, transform, material)
}

// -- SOL EMERALD STUFF --
#[derive(Debug, Clone, Copy)]
pub struct SolEmeraldTabletParams {
    pub half_width: f32,
    pub half_length: f32,
    pub corner_cut: f32,
    pub table_scale: f32,
    pub bevel_height: f32,
    pub girdle_thickness: f32,
}

impl SolEmeraldTabletParams {
    pub fn default_sol_emerald(scale: f32) -> Self {
        Self {
            half_width: 0.42 * scale,
            half_length: 0.50 * scale,
            corner_cut: 0.14 * scale,
            table_scale: 0.72,
            bevel_height: 0.12 * scale,
            girdle_thickness: 0.11 * scale,
        }
    }
}

pub fn create_sol_emerald_tablet(
    params: SolEmeraldTabletParams,
    transform: Mat4,
    material: Material,
) -> PolyMesh {
    let w = params.half_width;
    let l = params.half_length;
    let c = params.corner_cut.min(w * 0.45).min(l * 0.45);

    let outline = [
        Vec3::new(w, 0.0, l - c),
        Vec3::new(w, 0.0, -(l - c)),
        Vec3::new(w - c, 0.0, -l),
        Vec3::new(-(w - c), 0.0, -l),
        Vec3::new(-w, 0.0, -(l - c)),
        Vec3::new(-w, 0.0, l - c),
        Vec3::new(-(w - c), 0.0, l),
        Vec3::new(w - c, 0.0, l),
    ];
    let n = outline.len();

    let half_total = 0.5 * (params.bevel_height + params.girdle_thickness);
    let y_back = -half_total;
    let y_girdle_top = y_back + params.girdle_thickness;
    let y_table = half_total;

    let mut vertices = Vec::with_capacity(n * 3);
    let mut normals = Vec::with_capacity(44);
    let mut triangles = Vec::with_capacity(44);

    let mut push_ring = |scale: f32, y: f32| -> usize {
        let start = vertices.len();
        for p in &outline {
            vertices.push(Vec3::new(p.x * scale, y, p.z * scale));
        }
        start
    };

    let r_table = push_ring(params.table_scale, y_table);
    let r_girdle_top = push_ring(1.0, y_girdle_top);
    let r_flat_back = push_ring(1.0, y_back);

    // Front octagonal table (6 triangles)
    for i in 1..(n - 1) {
        push_flat_triangle(
            &vertices,
            &mut normals,
            &mut triangles,
            r_table,
            r_table + i,
            r_table + i + 1,
        );
    }

    // 8 beveled crown facets + 8 vertical girdle sides
    stitch_coplanar_ring(&vertices, &mut normals, &mut triangles, r_table, r_girdle_top, n);
    stitch_coplanar_ring(&vertices, &mut normals, &mut triangles, r_girdle_top, r_flat_back, n);

    // Flat octagonal back cap (6 triangles, no culet)
    for i in 1..(n - 1) {
        push_flat_triangle(
            &vertices,
            &mut normals,
            &mut triangles,
            r_flat_back,
            r_flat_back + i + 1,
            r_flat_back + i,
        );
    }

    PolyMesh::new(vertices, normals, triangles, transform, material)
}

// -- PHANTOM RUBY STUFF
#[derive(Debug, Clone, Copy)]
pub struct PhantomRubyParams {
    pub radius: f32,
}

impl PhantomRubyParams {
    pub fn new(radius: f32) -> Self {
        Self { radius }
    }
}

pub fn create_phantom_ruby(
    params: PhantomRubyParams,
    transform: Mat4,
    material: Material,
) -> PolyMesh {
    let phi = (1.0 + 5.0_f32.sqrt()) * 0.5;
    let inv_len = params.radius / (1.0 + phi * phi).sqrt();

    // Rotate +90 deg around Z so triangle (2, 8, 9) becomes an upward-pointing
    // front equilateral triangle matching the Sonic Mania Phantom Ruby trophy.
    let face_front = Quat::from_rotation_z(FRAC_PI_2);

    let raw_vertices = [
        Vec3::new(-1.0,  phi,  0.0), // 0
        Vec3::new( 1.0,  phi,  0.0), // 1
        Vec3::new(-1.0, -phi,  0.0), // 2 -> rotates to (+phi, -1, 0)
        Vec3::new( 1.0, -phi,  0.0), // 3
        Vec3::new( 0.0, -1.0,  phi), // 4
        Vec3::new( 0.0,  1.0,  phi), // 5
        Vec3::new( 0.0, -1.0, -phi), // 6
        Vec3::new( 0.0,  1.0, -phi), // 7
        Vec3::new( phi,  0.0, -1.0), // 8
        Vec3::new( phi,  0.0,  1.0), // 9 -> rotates to (0, +phi, +1) top-front apex
        Vec3::new(-phi,  0.0, -1.0), // 10
        Vec3::new(-phi,  0.0,  1.0), // 11
    ];

    let vertices: Vec<Vec3> = raw_vertices
        .iter()
        .map(|&v| face_front * (v * inv_len))
        .collect();

    let faces: [[usize; 3]; 20] = [
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];

    let mut normals = Vec::with_capacity(20);
    let mut triangles = Vec::with_capacity(20);

    for [i0, i1, i2] in faces {
        push_flat_triangle(&vertices, &mut normals, &mut triangles, i0, i1, i2);
    }

    PolyMesh::new(vertices, normals, triangles, transform, material)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_round_brilliant_mesh() {
        let params = RoundBrilliantParams::ideal_brilliant(1.0);
        let mat = Material::new(Vec3::new(0.2, 1.0, 0.2), Vec3::ONE, 32.0);
        let mesh = create_round_brilliant(params, Mat4::IDENTITY, mat);

        assert_eq!(mesh.triangles.len(), 110);

        for [(v0, n0), (v1, n1), (v2, n2)] in &mesh.triangles {
            assert_eq!(n0, n1);
            assert_eq!(n1, n2);

            let p0 = mesh.vertices[*v0 as usize];
            let p1 = mesh.vertices[*v1 as usize];
            let p2 = mesh.vertices[*v2 as usize];
            let normal = mesh.normals[*n0 as usize];

            let centroid = (p0 + p1 + p2) / 3.0;
            assert!(normal.dot(centroid) > 0.0, "Normal must point outward");
        }
    }

    fn assert_valid_convex_gem(mesh: &PolyMesh, expected_tris: usize) {
        assert_eq!(mesh.triangles.len(), expected_tris);

        for [(v0, n0), (v1, n1), (v2, n2)] in &mesh.triangles {
            assert_eq!(n0, n1);
            assert_eq!(n1, n2);

            let p0 = mesh.vertices[*v0 as usize];
            let p1 = mesh.vertices[*v1 as usize];
            let p2 = mesh.vertices[*v2 as usize];
            let normal = mesh.normals[*n0 as usize];

            let area2 = (p1 - p0).cross(p2 - p0).length();
            assert!(area2 > 1e-6, "Degenerate triangle detected");

            let centroid = (p0 + p1 + p2) / 3.0;
            assert!(normal.dot(centroid) > 0.0, "Normal points inward");
        }
    }

    #[test]
    fn test_all_four_gemstone_cuts() {
        let mat = Material::new_gemstone(1.58, Vec3::new(3.0, 0.25, 2.5), 128.0);

        let brilliant = create_round_brilliant(
            RoundBrilliantParams::ideal_brilliant(1.0),
            Mat4::IDENTITY,
            mat.clone(),
        );
        assert_valid_convex_gem(&brilliant, 110);

        let hex = create_hexagonal_tablet(
            HexagonalTabletParams::default_time_stone(1.0),
            Mat4::IDENTITY,
            mat.clone(),
        );
        assert_valid_convex_gem(&hex, 32);

        let emerald = create_sol_emerald_tablet(
            SolEmeraldTabletParams::default_sol_emerald(1.0),
            Mat4::IDENTITY,
            mat.clone(),
        );
        assert_valid_convex_gem(&emerald, 44);

        let ruby = create_phantom_ruby(
            PhantomRubyParams::new(0.5),
            Mat4::IDENTITY,
            mat,
        );
        assert_valid_convex_gem(&ruby, 20);
    }
}