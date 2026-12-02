use crate::{DepthBufferTexture, MultiSampleTexture};

#[derive(Debug)]
pub struct RenderTarget {
    depth: DepthBufferTexture,
    msaa: MultiSampleTexture,
}

impl RenderTarget {
    #[must_use]
    pub const fn new(depth: DepthBufferTexture, msaa: MultiSampleTexture) -> Self {
        Self { depth, msaa }
    }
}

impl RenderTarget {
    #[inline]
    pub fn resize(&mut self, device: &wgpu::Device, size: plam::Extent) {
        self.depth.resize(device, size);
        self.msaa.resize(device, size);
    }

    #[inline]
    #[must_use]
    pub const fn depth(&self) -> &DepthBufferTexture {
        &self.depth
    }

    #[inline]
    #[must_use]
    pub const fn msaa(&self) -> &MultiSampleTexture {
        &self.msaa
    }
}
