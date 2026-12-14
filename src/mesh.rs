use std::fs::File;
use std::io::{BufRead, BufReader};
use glam::Vec3;
use crate::shape::{PolyMesh, TriangleIndices, Hit, Material};
use crate::camera::Ray;

impl PolyMesh {
    pub fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let mut closest_hit: Option<Hit> = None;
        let mut closest_t = t_max;

        for tri in &self.triangles {
            let a = self.vertices[tri.v_indices[0]];
            let b = self.vertices[tri.v_indices[1]];
            let c = self.vertices[tri.v_indices[2]];

            let e1 = b - a;
            let e2 = c - a;
            let p_vec = ray.direction.cross(e2);
            let det = e1.dot(p_vec);

            if det.abs() < 1e-8 { continue; }

            let inv_det = 1.0 / det;
            let t_vec = ray.origin - a;
            let beta = t_vec.dot(p_vec) * inv_det;
            if beta < 0.0 || beta > 1.0 { continue; }

            let q_vec = t_vec.cross(e1);
            let gamma = ray.direction.dot(q_vec) * inv_det;
            if gamma < 0.0 || beta + gamma > 1.0 { continue; }

            let t = e2.dot(q_vec) * inv_det;

            if t >= t_min && t < closest_t {
                closest_t = t;
                let world_p = ray.origin + ray.direction * t;

                let alpha = 1.0 - beta - gamma;
                let n0 = self.normals.get(tri.n_indices[0]).copied().unwrap_or(Vec3::Y);
                let n1 = self.normals.get(tri.n_indices[1]).copied().unwrap_or(Vec3::Y);
                let n2 = self.normals.get(tri.n_indices[2]).copied().unwrap_or(Vec3::Y);

                let mut int_normal = (n0 * alpha + n1 * beta + n2 * gamma).normalize();

                if ray.direction.dot(int_normal) > 0.0 {
                    int_normal = -int_normal;
                }

                closest_hit = Some(Hit {
                    t,
                    p: world_p,
                    n: int_normal,
                    material: self.material,
                });
            }
        }
        closest_hit
    }
}

pub fn load_obj(path: &str, material: Material) -> Result<PolyMesh, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    
    let mut vertices = Vec::new();
    let mut normals = Vec::new();
    let mut triangles = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.is_empty() { continue; }

        match tokens[0] {
            "v" => {
                vertices.push(Vec3::new(
                    tokens[1].parse()?,
                    tokens[2].parse()?,
                    tokens[3].parse()?,
                ));
            }
            "vn" => {
                normals.push(Vec3::new(
                    tokens[1].parse()?,
                    tokens[2].parse()?,
                    tokens[3].parse()?,
                ).normalize());
            }
            "f" => {
                let mut v_indices = [0; 3];
                let mut n_indices = [0; 3];

                for i in 0..3 {
                    let parts: Vec<&str> = tokens[i+1].split('/').collect();
                    v_indices[i] = parts[0].parse::<usize>()? - 1;
                    if parts.len() > 2 && !parts[2].is_empty() {
                        n_indices[i] = parts[2].parse::<usize>()? - 1;
                    }
                }
                triangles.push(TriangleIndices {
                    v_indices,
                    n_indices
                });
            }
            _ => {}
        }
    }

    if normals.is_empty() {
        normals = vec![Vec3::Y; vertices.len()];
    }

    Ok(PolyMesh {
        vertices,
        normals,
        triangles,
        material,
    })
}
