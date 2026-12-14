mod camera;
mod film;
mod render;
mod sphere;
mod plane;
mod shape;
mod mesh;
mod gemstone;

use glam::{vec3, Vec3};
use camera::Camera;
use film::Film;
use plane::Plane;
use render::render;
use shape::{Material, PointLight, PolyMesh};
use gemstone::{build_gemstone_mesh, flip_all_winding, pose_on_floor, CutStyle};
use std::time::Instant;

#[derive(Clone, Copy)]
enum RenderMode {
    Hero,
    BeforeOpaque,
    BugWinding,
}

fn build_scene_meshes(mode: RenderMode) -> Vec<PolyMesh> {
    let make_mat = |ior: f32, absorption: Vec3, shininess: f32| -> Material {
        match mode {
            RenderMode::BeforeOpaque => Material::opaque(
                absorption * 0.15,
                vec3(1.0 / absorption.x.max(0.1), 1.0 / absorption.y.max(0.1), 1.0 / absorption.z.max(0.1)).normalize() * 0.7,
                Vec3::splat(0.25),
                32.0,
            ),
            RenderMode::Hero | RenderMode::BugWinding => {
                Material::gemstone(ior, absorption, Vec3::splat(1.0), shininess)
            }
        }
    };

    let mut sapphire = build_gemstone_mesh(
        CutStyle::RoundBrilliant {
            radius: 1.0,
            crown_h: 0.34,
            pavilion_d: 0.88,
            table_ratio: 0.56,
            facets: 16,
        },
        vec3(-2.4, 0.88, 0.0),
        make_mat(1.77, vec3(1.3, 0.80, 0.12), 400.0),
    );
    pose_on_floor(&mut sapphire, vec3(-2.4, 0.88, 0.0), 35.0, 22.0);

    let mut emerald_cut = build_gemstone_mesh(
        CutStyle::EmeraldCut {
            half_w: 1.05,
            half_d: 0.85,
            chamfer: 0.24,
            crown_h: 0.28,
            pavilion_d: 0.82,
            table_scale: 0.65,
        },
        vec3(0.0, 0.82, 0.0),
        make_mat(2.417, vec3(0.18, 0.58, 0.34), 500.0),
    );
    pose_on_floor(&mut emerald_cut, vec3(0.0, 0.82, 0.0), 45.0, 0.0);

    let mut cabochon = build_gemstone_mesh(
        CutStyle::Cabochon {
            radius: 1.0,
            dome_h: 0.55,
            base_h: 0.25,
            rings: 7,
            facets: 32,
        },
        vec3(2.4, 0.25, 0.0),
        make_mat(1.58, vec3(1.30, 0.14, 0.85), 250.0),
    );
    pose_on_floor(&mut cabochon, vec3(2.4, 0.25, 0.0), 18.0, 0.0);

    let mut meshes = vec![sapphire, emerald_cut, cabochon];
    if matches!(mode, RenderMode::BugWinding) {
        for m in &mut meshes {
            flip_all_winding(m);
        }
    }
    meshes
}

fn main() {
    let width = 1280;
    let height = 720;

    let floor_mat = Material::opaque(
        vec3(0.10, 0.10, 0.10),
        vec3(0.36, 0.36, 0.37),
        vec3(0.02, 0.02, 0.02),
        20.0,
    );
    let floor_plane = vec![Plane {
        position: vec3(0.0, 0.0, 0.0),
        normal: Vec3::Y,
        material: floor_mat,
    }];

    let lights = vec![
        PointLight { position: vec3(4.0, 8.0, 5.0), intensity: vec3(0.60, 0.59, 0.57) },
        PointLight { position: vec3(-5.0, 6.0, 4.0), intensity: vec3(0.18, 0.18, 0.20) },
        PointLight { position: vec3(0.0, 9.0, -1.0), intensity: vec3(0.30, 0.30, 0.30) },
    ];

    let camera = Camera::new(
        vec3(0.0, 3.4, 6.8),
        vec3(0.0, 0.65, 0.0),
        width as f32 / height as f32,
        Vec3::Y,
        36.0,
    );
    let background = vec3(0.25, 0.27, 0.30);

    let jobs = [
        (RenderMode::Hero, "hero.png", 8),
        (RenderMode::BeforeOpaque, "before_opaque.png", 8),
        (RenderMode::BugWinding, "bug_winding.png", 2),
    ];

    for (mode, filename, max_depth) in jobs {
        let meshes = build_scene_meshes(mode);
        let total_triangles: usize = meshes.iter().map(|m| m.triangles.len()).sum();
        let thread_count = 1;
        println!("Triangles: {total_triangles}");

        let mut film = Film::new(width, height);
        let start = std::time::Instant::now();
        render(&mut film, &camera, &[], &floor_plane, &meshes, &lights, background, max_depth);
        let elapsed = start.elapsed();
        println!("Render time: {:.3}s", elapsed.as_secs_f64());

        film.save(filename);
        println!(
            "Saved {filename} | {}x{}, AA: 2x2 (4 spp), max_depth: {max_depth}, triangles: {total_triangles}, threads: {thread_count}, time: {:.3}s",
            width,
            height,
            elapsed.as_secs_f64()
        );
    }
}