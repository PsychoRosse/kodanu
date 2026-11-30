use {
    clama::Component,
    dum::{Camera, RawGpuCamera, RawGraphicsDevice},
    plam::{Extent, Mat4},
};

#[derive(Component, Debug)]
pub struct MainCamera {
    camera: Camera,
    raw_camera: RawGpuCamera,
}

impl MainCamera {
    pub fn new(camera: Camera, raw_camera: RawGpuCamera) -> Self {
        Self { camera, raw_camera }
    }
}

impl MainCamera {
    pub fn update(&mut self, device: &RawGraphicsDevice, view_projection: Mat4) {
        self.raw_camera.update(device, view_projection);
    }

    pub fn view_projection_matrix(&self, view_matrix: Mat4) -> Mat4 {
        self.camera.view_projection_matrix(view_matrix)
    }

    pub fn set_aspect_from_surface(&mut self, extent: Extent) {
        self.camera.set_aspect_from_surface(extent);
    }

    pub fn get(&self) -> &Camera {
        &self.camera
    }

    pub fn raw(&self) -> &RawGpuCamera {
        &self.raw_camera
    }
}
