use glam::Vec3;

pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self{
        Self {origin, direction}
    }
}

pub struct Camera {
    origin: Vec3,
    u: Vec3,
    v: Vec3,
    w: Vec3,

    viewport_w: f32,
    viewport_h: f32,
}

impl Camera {
    pub fn new(eye:Vec3, target:Vec3, aspect:f32, up:Vec3, fov:f32) -> Self {
        let theta = fov.to_radians();
        let h = (theta * 0.5).tan();

        let viewport_h = 2.0 * h;
        let viewport_w = viewport_h * aspect;

        let w: Vec3 = (eye - target).normalize();
        let u = up.cross(w).normalize();
        let v = w.cross(u);

        Self {
            origin: eye, u, v, w, viewport_h, viewport_w,
        }
    }

    pub fn get_ray(&self, s:f32, t:f32) -> Ray {
        let horizontal = self.viewport_w * self.u;
        let vertical = self.viewport_h * self.v;

        let lower_left = self.origin - self.w - horizontal * 0.5 - vertical * 0.5;   
        let p = lower_left + s * horizontal + t * vertical;
        
        Ray::new(self.origin, p - self.origin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{vec3, Vec3};

    #[test]
    fn camera_center_ray_points_to_target(){
        let camera = Camera::new(
            vec3(0.0, 0.0, 0.0),
            vec3(0.0, 0.0, -1.0),
            1.0,
            Vec3::Y,
            90.0,
        );

        let ray = camera.get_ray(0.5, 0.5);

        assert!(ray.direction.x.abs() < 0.0001);
        assert!(ray.direction.y.abs() < 0.0001);
        assert!((ray.direction.z + 1.0).abs() < 0.0001);
    }
}