use glam::{vec3,Vec3};
use crate::camera::{Camera, Ray};
use crate::film::{Color, Film};
use crate::sphere::Sphere;
use crate::plane::Plane;
use crate::shape::{Hit, Material, PointLight, PolyMesh};

const AA: u32 = 2;       
const EPSILON: f32 = 5e-4;

pub fn render(film: &mut Film, camera: &Camera, spheres: &[Sphere], planes: &[Plane], meshes: &[PolyMesh], lights: &[PointLight], background: Color, max_depth:u32) {
    let width = film.width();
    let height = film.height();

    for y in 0..height {
        for x in 0..width {
            let mut sum = Vec3::ZERO;
            for i in 0..AA {
                for j in 0..AA {
                    let s = (x as f32 + (i as f32 + 0.5) / AA as f32) / width as f32;
                    let t = 1.0 - (y as f32 + (j as f32 + 0.5) / AA as f32) / height as f32;
                    let ray = camera.get_ray(s, t);
                    let color = trace_ray(&ray, None, 0, max_depth, spheres, planes, meshes, lights, background);
                    sum += tone_map(color);
                }
            }
            film.set_pixel(x, y, sum / (AA * AA) as f32);
        }
    }
}

fn tone_map(c: Color) -> Color {
    let top = c * (2.51 * c + Vec3::splat(0.03));
    let bottom = c * (2.43 * c + Vec3::splat(0.59)) + Vec3::splat(0.14);
    (top / bottom).clamp(Vec3::ZERO, Vec3::ONE)
}

fn studio_environment(dir: Vec3) -> Color {
    let d = dir.normalize();
    let mut color = if d.y > 0.0 {
        vec3(0.04, 0.04, 0.05) 
    } else {
        vec3(0.22, 0.22, 0.23)
    };
    let lamps = [
        vec3(0.5, 0.7, 0.5),
        vec3(-0.8, 0.45, 0.35),
        vec3(0.0, 1.0, -0.15),
        vec3(-0.3, 0.35, -0.9),
        vec3(0.9, 0.25, -0.3),
    ];
    for lamp in lamps {
        if d.dot(lamp.normalize()) > 0.95 {
            color += Vec3::splat(3.5);
        }
    }
    color
}

fn studio_background(dir: Vec3) -> Color {
    let d = dir.normalize();
    let h = d.y.clamp(-0.2, 0.8);
    let t = ((h + 0.2) / 1.0).clamp(0.0, 1.0);
    let horizon = vec3(0.30, 0.30, 0.32);   
    let upper_dark = vec3(0.003, 0.003, 0.004);
    horizon.lerp(upper_dark, t.powf(0.85))
}

fn trace_ray(
    ray: &Ray,
    inside_medium: Option<Material>,
    depth: u32,
    max_depth:u32,
    spheres: &[Sphere],
    planes: &[Plane],
    meshes: &[PolyMesh],
    lights: &[PointLight],
    background: Color,
) -> Color{
    if depth >= max_depth{
        return Vec3::ZERO;
    }
    let mut closest_t = f32::INFINITY;
    let mut closest_hit: Option<Hit> = None;

    for sphere in spheres {
        if let Some(hit) = sphere.hit(ray, 0.001, closest_t) {
            closest_t = hit.t;
            closest_hit = Some(hit);
        }
    }
    for plane in planes {
        if let Some(hit) = plane.hit(&ray, 0.001, closest_t) {
            closest_t = hit.t;
            closest_hit = Some(hit);
        }
    }
    for mesh in meshes {
        if let Some(hit) = mesh.hit(&ray, 0.001, closest_t) {
            closest_t = hit.t;
            closest_hit = Some(hit);
        }
    }

    let Some(hit) = closest_hit else {
        let _ = background;
        if depth == 0 {
            return studio_background(ray.direction);
        }
        return studio_environment(ray.direction);
    };

    let mut attenuation = Vec3::ONE;
    if let Some(mat) = inside_medium{
        attenuation = (-mat.absorption * hit.t).exp();
    }

    let shaded = if hit.material.is_dielectric{
        shade_gemstone(
            ray,
            &hit,
            inside_medium,
            depth,
            max_depth,
            spheres,
            planes,
            meshes,
            lights,
            background,
        )
    } else {
        let lit = shade_pixel(&hit, lights, spheres, planes, meshes, ray.origin);
        let distance = vec3(hit.p.x, 0.0, hit.p.z + 1.0).length();
        let fade = ((distance - 3.5) / 6.5).clamp(0.0, 1.0);
        lit.lerp(vec3(0.003, 0.003, 0.004), fade)
    };

     attenuation * shaded
}

fn facet_specular(hit: &Hit, view_dir: Vec3, normal: Vec3, lights: &[PointLight]) -> Color {
    let mut spec_total = Vec3::ZERO;
    for light in lights {
        let to_light = light.position - hit.p;
        let l = to_light.normalize();
        let h = (view_dir + l).normalize();
        let n_dot_h = normal.dot(h).max(0.0);
        spec_total += hit.material.specular
            * light.intensity
            * n_dot_h.powf(hit.material.shininess);
    }
    spec_total * 1.2 
}

fn shade_gemstone(
    ray: &Ray,
    hit: &Hit,
    inside_medium: Option<Material>,
    depth: u32,
    max_depth:u32,
    spheres: &[Sphere],
    planes: &[Plane],
    meshes: &[PolyMesh],
    lights: &[PointLight],
    background: Color,
) -> Color {
    let d = ray.direction.normalize();
    let entering = inside_medium.is_none();
    let mut n = hit.n.normalize();
    if d.dot(n) > 0.0 {
        n = -n; 
    }
    let (eta_i, eta_t, next_medium) = if entering {
        (1.0, hit.material.ior, Some(hit.material))
    } else {
        (hit.material.ior, 1.0, None)
    };

    let spec = if entering {
        facet_specular(hit, -d, n, lights)
    } else {
        Vec3::ZERO
    };

    let eta = eta_i / eta_t;
    let cos_theta_i = (-d).dot(n).clamp(0.0, 1.0);
    let sin2_theta_t = eta * eta * (1.0 - cos_theta_i * cos_theta_i);
    let reflect_dir = (d - 2.0 * d.dot(n) * n).normalize();

    // Total Internal Reflection when sin^2(theta_t) > 1.0
    if sin2_theta_t > 1.0 {
        let tir_ray = Ray {
            origin: hit.p + n * EPSILON,
            direction: reflect_dir,
        };
        return trace_ray(
            &tir_ray,
            inside_medium,
            depth + 1,
            max_depth,
            spheres,
            planes,
            meshes,
            lights,
            background,
        ) + spec;
    }

    // Schlick's approximation for Fresnel reflectance
    let r0 = ((eta_i - eta_t) / (eta_i + eta_t)).powi(2);
    let cos_theta_t = (1.0 - sin2_theta_t).max(0.0).sqrt();
    let cos_f = if entering { cos_theta_i } else { cos_theta_t };
    let fresnel = r0 + (1.0 - r0) * (1.0 - cos_f).powf(5.0);
    let refract_dir = (eta * d + (eta * cos_theta_i - cos_theta_t) * n).normalize();

    let refl_ray = Ray {
        origin: hit.p + n * EPSILON,
        direction: reflect_dir,
    };
    let refr_ray = Ray {
        origin: hit.p - n * EPSILON,
        direction: refract_dir,
    };

    let refl_color = trace_ray(
        &refl_ray,
        inside_medium,
        depth + 1,
        max_depth,
        spheres,
        planes,
        meshes,
        lights,
        background,
    );
    let refr_color = trace_ray(
        &refr_ray,
        next_medium,
        depth + 1,
        max_depth,
        spheres,
        planes,
        meshes,
        lights,
        background,
    );

    fresnel * refl_color + (1.0 - fresnel) * refr_color + spec
}

fn shade_pixel(hit: &Hit, lights: &[PointLight], spheres: &[Sphere], planes: &[Plane], meshes: &[PolyMesh], camera_origin: Vec3) -> Color {
    let diffuse_color = hit.material.diffuse;

    let mut color = hit.material.ambient * diffuse_color;

    let n = hit.n.normalize();
    let v = (camera_origin - hit.p).normalize();
    let epsilon = 0.001;

    for light in lights {
        let to_light = light.position - hit.p;
        let light_dist = to_light.length();
        let l = to_light.normalize();

        let shadow_ray = Ray { origin: hit.p + n * epsilon, direction: l };
        
        let blocked = spheres.iter().any(|s| s.hit(&shadow_ray, epsilon, light_dist).is_some())
            || planes.iter().any(|p| p.hit(&shadow_ray, epsilon, light_dist).is_some());
        if blocked {
            continue;
        }

        let mut tint = Vec3::ONE;
        for mesh in meshes {
            if mesh.hit(&shadow_ray, epsilon, light_dist).is_some() {
                tint *= (-mesh.material.absorption * 0.9).exp();
            }
        }

        let n_dot_l = n.dot(l).max(0.0);
        let diffuse = diffuse_color * light.intensity * n_dot_l;

        let h = (v + l).normalize();
        let n_dot_h = n.dot(h).max(0.0);
        let specular = hit.material.specular * light.intensity * n_dot_h.powf(hit.material.shininess);

        color += tint * (diffuse + specular); 
    }

    color 
}
