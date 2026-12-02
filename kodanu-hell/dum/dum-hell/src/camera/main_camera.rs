use crate::{Camera, RawGpuCamera, RawGraphicsDevice};

#[derive(clama::Component, Debug)]
pub struct MainCamera {
    camera: Camera,
    raw_camera: RawGpuCamera,
}

impl MainCamera {
    #[must_use]
    pub const fn new(camera: Camera, raw_camera: RawGpuCamera) -> Self {
        Self { camera, raw_camera }
    }
}

impl MainCamera {
    #[inline]
    pub fn update(&mut self, device: &RawGraphicsDevice, view_projection: plam::Mat4) {
        self.raw_camera.update(device, view_projection);
    }

    #[inline]
    #[must_use]
    pub fn view_projection_matrix(&self, view_matrix: plam::Mat4) -> plam::Mat4 {
        self.camera.view_projection_matrix(view_matrix)
    }

    #[inline]
    pub const fn set_aspect_from_surface(&mut self, extent: plam::Extent) {
        self.camera.set_aspect_from_surface(extent);
    }

    #[inline]
    #[must_use]
    pub const fn get(&self) -> &Camera {
        &self.camera
    }

    #[inline]
    #[must_use]
    pub const fn raw(&self) -> &RawGpuCamera {
        &self.raw_camera
    }
}
