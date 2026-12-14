use glam::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Material {
    pub ambient: Vec3,
    pub diffuse: Vec3,
    pub specular: Vec3,
    pub shininess: f32,
    pub ior: f32,
    pub is_dielectric: bool,
    pub absorption: Vec3,
}
impl Material{
    pub fn opaque(ambient:Vec3, diffuse: Vec3, specular: Vec3, shininess: f32) -> Self {
        Self{
            ambient,
            diffuse,
            specular,
            shininess,
            is_dielectric: false,
            ior: 1.0,
            absorption: Vec3::ZERO,
        }
    }
    pub fn gemstone(ior: f32, absorption: Vec3, specular_tint: Vec3, shininess:f32) -> Self{
        Self{
            ambient: Vec3::ZERO,
            diffuse: Vec3::ZERO,
            specular: specular_tint,
            shininess,
            is_dielectric: true,
            ior,
            absorption,
        }
    }
}

pub struct PointLight {
    pub position: Vec3,
    pub intensity: Vec3,
}

pub struct Hit{
    pub t: f32,
    pub p: Vec3,
    pub n: Vec3,
    pub material: Material,
}

#[derive(Clone, Copy, Debug)]
pub struct TriangleIndices {
    pub v_indices: [usize; 3],
    pub n_indices: [usize; 3],
}

pub struct PolyMesh {
    pub vertices: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub triangles: Vec<TriangleIndices>,
    pub material: Material,
}

