use dum::{RawGpuMaterial, RawGpuMesh, RawGpuModel};

pub struct RenderItem {
    mesh: RawGpuMesh,
    model: RawGpuModel,
    material: RawGpuMaterial,
}

impl RenderItem {
    pub fn new(mesh: RawGpuMesh, model: RawGpuModel, material: RawGpuMaterial) -> Self {
        Self {
            mesh,
            model,
            material,
        }
    }
}

impl RenderItem {
    pub fn mesh(&self) -> &RawGpuMesh {
        &self.mesh
    }

    pub fn model(&self) -> &RawGpuModel {
        &self.model
    }

    pub fn material(&self) -> &RawGpuMaterial {
        &self.material
    }
}
