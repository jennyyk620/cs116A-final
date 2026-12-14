use std::f32::consts::PI;
use glam::Vec3;
use crate::shape::{Material, PolyMesh, TriangleIndices};

#[derive(Clone, Copy, Debug)]
pub enum CutStyle{
    RoundBrilliant{
        radius: f32,
        crown_h: f32,
        pavilion_d: f32,
        table_ratio: f32,
        facets: usize,
    },
    EmeraldCut {
        half_w: f32,
        half_d: f32,
        chamfer: f32,
        crown_h: f32,
        pavilion_d: f32,
        table_scale: f32,
    },

    Cabochon {
        radius: f32,
        dome_h: f32,
        base_h: f32,
        rings: usize,
        facets: usize,
    },
}

struct MeshBuilder {
    vertices: Vec<Vec3>,
    normals: Vec<Vec3>,
    triangles: Vec<TriangleIndices>,
    center: Vec3,
}

impl MeshBuilder {
    fn new(center: Vec3) -> Self {
        Self {
            vertices: Vec::new(),
            normals: Vec::new(),
            triangles: Vec::new(),
            center,
        }
    }

    fn add_tri(&mut self, a: Vec3, b: Vec3, c: Vec3) {
        let n = (b - a).cross(c - a);
        if n.length_squared() < 1e-12 {
            return;
        }

        let centroid = (a+b+c) / 3.0;
        let (v0,v1,v2) = if n.normalize().dot(centroid - self.center) < 0.0{
            (a,c,b)
        } else {
            (a,b,c)
        };

        let face_normal = (v1-v0).cross(v2-v0).normalize();
        let base_v = self.vertices.len();
        let base_n = self.normals.len();

        self.vertices.extend_from_slice(&[v0, v1, v2]);
        self.normals.push(face_normal);
        self.triangles.push(TriangleIndices{
            v_indices: [base_v, base_v + 1, base_v + 2],
            n_indices: [base_n, base_n, base_n],
        });
    }

    fn add_band(&mut self, ring_a: &[Vec3], ring_b: &[Vec3]) {
        let len = ring_a.len();
        for i in 0..len {
            let next = (i + 1) % len;
            self.add_tri(ring_a[i], ring_a[next], ring_b[next]);
            self.add_tri(ring_a[i], ring_b[next], ring_b[i]);
        }
    }

    fn add_fan(&mut self, ring: &[Vec3], tip: Vec3, flip_order: bool){
        let len = ring.len();
        for i in 0..len {
            let next = (i + 1) % len;
            if flip_order{
                self.add_tri(tip, ring[next], ring[i]);
            } else {
                self.add_tri(ring[i], ring[next], tip);
            }
        }
    }
}
    fn ring_circle(center: Vec3, radius: f32, y: f32, count: usize) -> Vec<Vec3>{
        (0..count)
            .map(|i| {
                let angle = 2.0 * PI * (i as f32) / (count as f32);
                Vec3::new(
                    center.x + radius * angle.cos(),
                    y,
                    center.z + radius * angle.sin(),
                )
            })
            .collect()
    }

    fn ring_octagon(center:Vec3, half_w: f32, half_d: f32, chamfer: f32, scale: f32, y: f32) -> Vec<Vec3> {
        let w = half_w * scale;
        let d = half_d * scale;
        let c = (chamfer * scale).min(w * 0.45).min(d * 0.45);
        vec![
            Vec3::new(center.x - w + c, y, center.z - d),
            Vec3::new(center.x + w - c, y, center.z - d),
            Vec3::new(center.x + w, y, center.z - d + c),
            Vec3::new(center.x + w, y, center.z + d - c),
            Vec3::new(center.x + w - c, y, center.z + d),
            Vec3::new(center.x - w + c, y, center.z + d),
            Vec3::new(center.x - w, y, center.z + d - c),
            Vec3::new(center.x - w, y, center.z - d + c),
        ]
    }

    pub fn pose_on_floor(mesh: &mut PolyMesh, center: Vec3, tilt_deg: f32, roll_deg: f32) {
        let q = glam::Quat::from_rotation_x(tilt_deg.to_radians())
            * glam::Quat::from_rotation_z(roll_deg.to_radians());
        for v in mesh.vertices.iter_mut() {
            *v = center + q * (*v - center);
        }
        for n in mesh.normals.iter_mut() {
            *n = q * *n;
        }
        let lowest = mesh.vertices.iter().map(|v| v.y).fold(f32::INFINITY, f32::min);
        for v in mesh.vertices.iter_mut() {
            v.y += 0.003 - lowest;
        }
    }

    pub fn build_gemstone_mesh(cut: CutStyle, center: Vec3, material: Material) -> PolyMesh{
        let mut b = MeshBuilder::new(center);

        match cut{
            CutStyle::RoundBrilliant {
                radius,
                crown_h,
                pavilion_d,
                table_ratio,
                facets,
            } => {

            let ring = |r: f32, y: f32, turn: f32| -> Vec<Vec3> {
                (0..facets)
                    .map(|i| {
                        let angle = 2.0 * PI * (i as f32 + turn) / facets as f32;
                        Vec3::new(center.x + r * angle.cos(), y, center.z + r * angle.sin())
                    })
                    .collect()
            };
            let y_top = center.y + crown_h;
            let y_mid_c = center.y + crown_h * 0.55;
            let y_g_top = center.y + crown_h * 0.12;
            let y_g_bot = center.y - crown_h * 0.12;
            let y_mid_p = center.y - pavilion_d * 0.52;
            let y_bot = center.y - pavilion_d;

            let r_table = ring(radius * table_ratio, y_top, 1.0);
            let r_crown = ring(radius * (0.5 + 0.5 * table_ratio), y_mid_c, 0.5);
            let r_girdle_t = ring(radius, y_g_top, 0.0);
            let r_girdle_b = ring(radius, y_g_bot, 0.0);
            let r_pav = ring(radius * 0.55, y_mid_p, -0.5);

            b.add_fan(&r_table, Vec3::new(center.x, y_top, center.z), true);
            b.add_band(&r_table, &r_crown);
            b.add_band(&r_crown, &r_girdle_t);
            b.add_band(&r_girdle_t, &r_girdle_b);
            b.add_band(&r_girdle_b, &r_pav);
            b.add_fan(&r_pav, Vec3::new(center.x, y_bot, center.z), false);
        }
            CutStyle::EmeraldCut {
                half_w,
                half_d,
                chamfer,
                crown_h,
                pavilion_d,
                table_scale,
        } => {
            let y_top = center.y + crown_h;
            let y_mid_c = center.y + crown_h * 0.5;
            let y_girdle = center.y;
            let y_mid_p = center.y - pavilion_d * 0.55;
            let y_bot = center.y - pavilion_d;

            let r_table = ring_octagon(center, half_w, half_d, chamfer, table_scale, y_top);
            let r_crown = ring_octagon(center, half_w, half_d, chamfer, 0.5 * (1.0 + table_scale), y_mid_c);
            let r_girdle = ring_octagon(center, half_w, half_d, chamfer, 1.0, y_girdle);
            let r_pav = ring_octagon(center, half_w, half_d, chamfer, 0.58, y_mid_p);
            let r_keel = ring_octagon(center, half_w, half_d, chamfer * 0.4, 0.18, y_bot);

            b.add_fan(&r_table, Vec3::new(center.x, y_top, center.z), true);
            b.add_band(&r_table, &r_crown);
            b.add_band(&r_crown, &r_girdle);
            b.add_band(&r_girdle, &r_pav);
            b.add_band(&r_pav, &r_keel);
            b.add_fan(&r_keel, Vec3::new(center.x, y_bot, center.z), false);
        }
            CutStyle::Cabochon { 
                radius, 
                dome_h, 
                base_h, 
                rings, 
                facets 
            } => {
                let y_base = center.y - base_h;
                let base_ring = ring_circle(center, radius, y_base, facets);
                b.add_fan(&base_ring, Vec3::new(center.x, y_base, center.z), false);

                let mut prev_ring = base_ring;
                for r in 0..rings {
                    let t = (r as f32) / (rings as f32);
                    let elev = t * (PI * 0.48);
                    let cur_ring = ring_circle(
                        center,
                        radius * elev.cos(),
                        center.y + dome_h * elev.sin(),
                        facets,
                    );
                    b.add_band(&prev_ring, &cur_ring);
                    prev_ring = cur_ring;
                }
                b.add_fan(&prev_ring, Vec3::new(center.x, center.y + dome_h, center.z), true);
            }
        }

        PolyMesh{
            vertices: b.vertices,
            normals: b.normals,
            triangles: b.triangles,
            material,
        }
    }
    pub fn flip_all_winding(mesh: &mut PolyMesh) {
        for tri in mesh.triangles.iter_mut() {
            tri.v_indices.swap(1, 2);
        }
        for n in mesh.normals.iter_mut() {
            *n = -*n;
        }
    }


    