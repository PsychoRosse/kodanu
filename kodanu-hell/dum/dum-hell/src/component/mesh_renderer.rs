use crate::{Material, Mesh, Shader};

#[derive(clama::Component, Debug, Clone)]
pub struct MeshRenderer {
    mesh: Mesh,
    material: Material,
    shader: Shader,
}

impl MeshRenderer {
    #[must_use]
    pub const fn new(mesh: Mesh, material: Material, shader: Shader) -> Self {
        Self {
            mesh,
            material,
            shader,
        }
    }
}

impl MeshRenderer {
    #[inline]
    #[must_use]
    pub const fn mesh(&self) -> &Mesh {
        &self.mesh
    }

    #[inline]
    #[must_use]
    pub const fn material(&self) -> &Material {
        &self.material
    }

    #[inline]
    #[must_use]
    pub const fn shader(&self) -> &Shader {
        &self.shader
    }
}
