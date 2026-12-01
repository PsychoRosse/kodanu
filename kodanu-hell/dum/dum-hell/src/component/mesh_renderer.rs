use crate::{Material, Mesh};

#[derive(clama::Component, Debug, Clone)]
pub struct MeshRenderer {
    mesh: Mesh,
    material: Material,
}

impl MeshRenderer {
    #[inline]
    pub fn new(mesh: Mesh, material: Material) -> Self {
        Self { mesh, material }
    }
}

impl MeshRenderer {
    #[inline]
    pub fn mesh(&self) -> &Mesh {
        &self.mesh
    }

    #[inline]
    pub fn material(&self) -> &Material {
        &self.material
    }
}
