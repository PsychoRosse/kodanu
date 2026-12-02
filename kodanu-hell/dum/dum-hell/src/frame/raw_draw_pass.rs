use crate::{RawGpuCamera, RawGpuMaterial, RawGpuMesh, RawGpuModel, RawRenderPipeline};

#[derive(Debug)]
pub struct RawDrawPass<'p> {
    raw: wgpu::RenderPass<'p>,
}

impl<'r> RawDrawPass<'r> {
    #[inline]
    #[must_use]
    pub(crate) const fn new(raw: wgpu::RenderPass<'r>) -> Self {
        Self { raw }
    }
}

impl<'p> RawDrawPass<'p> {
    #[inline]
    pub fn set_pipeline(&mut self, pipeline: &RawRenderPipeline) {
        self.raw.set_pipeline(pipeline.raw());
    }

    #[inline]
    pub fn set_camera(&mut self, camera: &RawGpuCamera) {
        self.raw.set_bind_group(0, camera.bind_group(), &[]);
    }

    #[inline]
    pub fn draw(&mut self, mesh: &RawGpuMesh, material: &RawGpuMaterial, model: &RawGpuModel) {
        self.raw.set_bind_group(1, material.bind_group(), &[]);
        self.raw.set_bind_group(2, model.bind_group(), &[]);

        self.raw
            .set_vertex_buffer(0, mesh.vertex_buffer().slice(..));

        self.raw
            .set_index_buffer(mesh.index_buffer().slice(..), wgpu::IndexFormat::Uint32);

        self.raw.draw_indexed(0..mesh.index_count(), 0, 0..1);
    }
}
