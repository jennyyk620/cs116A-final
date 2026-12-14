use glam::Vec3;
use crate::shape::{Hit, Material};
use crate::camera::Ray;


pub struct Plane {
    pub position: Vec3,
    pub normal: Vec3,
    pub material: Material,
}

impl Plane {
    pub fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        
        let denom = ray.direction.dot(self.normal);

        if denom.abs() < 1e-6 {
            return None;
        }

        let t = (self.position - ray.origin).dot(self.normal) / denom;

        if t < t_min || t > t_max {
            return None;
        }

        let world_p = ray.origin + t * ray.direction;
        let outward_normal = if denom < 0.0 { self.normal } else { -self.normal };
        Some(Hit { t, p: world_p, n: outward_normal, material: self.material })
    }
}