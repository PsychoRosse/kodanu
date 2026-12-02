use crate::{DepthBufferTexture, DrawPassDescriptor, MultiSampleTexture, RawDrawPass};

#[derive(Debug)]
pub struct RawFrame<'f> {
    output: wgpu::SurfaceTexture,
    view: wgpu::TextureView,
    encoder: wgpu::CommandEncoder,
    depth: &'f DepthBufferTexture,
    msaa: &'f MultiSampleTexture,
    suboptimal: bool,
}

impl<'f> RawFrame<'f> {
    #[inline]
    pub(crate) const fn new(
        output: wgpu::SurfaceTexture,
        view: wgpu::TextureView,
        encoder: wgpu::CommandEncoder,
        depth: &'f DepthBufferTexture,
        msaa: &'f MultiSampleTexture,
        suboptimal: bool,
    ) -> Self {
        Self {
            output,
            view,
            encoder,
            depth,
            msaa,
            suboptimal,
        }
    }
}

impl<'f> RawFrame<'f> {
    #[inline]
    #[must_use]
    pub const fn is_suboptimal(&self) -> bool {
        self.suboptimal
    }

    #[inline]
    pub fn render_pass<F>(&mut self, descriptor: DrawPassDescriptor, callback: F)
    where
        F: FnOnce(&mut RawDrawPass),
    {
        let inner = self.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Render Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: self.msaa.view(),
                resolve_target: Some(&self.view),
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(descriptor.color.to_wgpu()),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: self.depth.view(),
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        let mut pass = RawDrawPass::new(inner);

        callback(&mut pass);
    }

    #[inline]
    #[must_use]
    pub(crate) fn take_output_encoder(self) -> (wgpu::SurfaceTexture, wgpu::CommandEncoder) {
        let Self {
            output, encoder, ..
        } = self;

        (output, encoder)
    }
}
