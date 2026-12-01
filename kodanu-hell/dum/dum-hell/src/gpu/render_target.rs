use crate::{DepthBufferTexture, MultiSampleTexture};

#[derive(Debug)]
pub struct RenderTarget {
    depth: DepthBufferTexture,
    msaa: MultiSampleTexture,
}

impl RenderTarget {
    pub fn new(depth: DepthBufferTexture, msaa: MultiSampleTexture) -> Self {
        Self { depth, msaa }
    }
}

impl RenderTarget {
    #[inline]
    pub fn resize(&mut self, device: &wgpu::Device, size: plam::Extent) {
        self.depth._resize(device, size);
        self.msaa._resize(device, size);
    }

    #[inline]
    pub fn depth(&self) -> &DepthBufferTexture {
        &self.depth
    }

    #[inline]
    pub fn msaa(&self) -> &MultiSampleTexture {
        &self.msaa
    }
}
