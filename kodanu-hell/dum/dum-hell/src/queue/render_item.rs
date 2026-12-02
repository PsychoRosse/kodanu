use crate::{RawGpuMaterial, RawGpuMesh, RawGpuModel, RawRenderPipeline};

#[derive(Debug)]
pub struct RenderItem {
    mesh: RawGpuMesh,
    model: RawGpuModel,
    material: RawGpuMaterial,
}

impl RenderItem {
    #[must_use]
    pub const fn new(mesh: RawGpuMesh, model: RawGpuModel, material: RawGpuMaterial) -> Self {
        Self {
            mesh,
            model,
            material,
        }
    }
}

impl RenderItem {
    #[inline]
    #[must_use]
    pub const fn mesh(&self) -> &RawGpuMesh {
        &self.mesh
    }

    #[inline]
    #[must_use]
    pub const fn model(&self) -> &RawGpuModel {
        &self.model
    }

    #[inline]
    #[must_use]
    pub const fn material(&self) -> &RawGpuMaterial {
        &self.material
    }

    #[inline]
    #[must_use]
    pub const fn pipeline(&self) -> &RawRenderPipeline {
        &self.material.pipeline()
    }
}
