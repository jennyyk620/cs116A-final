use glam::Vec3;
use crate::shape::{Hit, Material};
use crate::camera::Ray;

pub struct Sphere {
    pub c: Vec3,
    pub r: f32,
    pub material: Material,
}

impl Sphere {
    pub fn hit(&self, ray: &Ray, t_min:f32, t_max:f32) -> Option<Hit> {
        let ec = ray.origin - self.c;

        let a = ray.direction.dot(ray.direction);
        let b = 2.0 * ray.direction.dot(ec);
        let c = ec.dot(ec) - self.r * self.r;

        let disc = b * b - 4.0 * a * c;
        if disc < 0.0 {return None;}
        let sq = disc.sqrt();

        let mut t = (-b - sq) / (2.0 * a);
        if t < t_min || t > t_max{
            t = (-b + sq) / (2.0 * a);
            if t < t_min || t > t_max { return None;}
        }

        let world_p = ray.origin + t * ray.direction;
        let world_n = (world_p - self.c)/self.r;
        Some(Hit { t, p: world_p, n: world_n, material: self.material,})

    }
}

