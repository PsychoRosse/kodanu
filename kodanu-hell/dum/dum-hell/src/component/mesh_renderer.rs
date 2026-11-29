use crate::{Material, Mesh};

use clama::Component;

#[derive(Component, Debug, Clone)]
pub struct MeshRenderer {
    mesh: Mesh,
    material: Material,
}

impl MeshRenderer {
    pub fn new(mesh: Mesh, material: Material) -> Self {
        Self { mesh, material }
    }
}

impl MeshRenderer {
    pub fn mesh(&self) -> &Mesh {
        &self.mesh
    }

    pub fn material(&self) -> &Material {
        &self.material
    }
}
