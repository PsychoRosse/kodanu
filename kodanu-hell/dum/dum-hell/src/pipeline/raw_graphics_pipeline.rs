#[derive(Debug)]
pub struct RawGraphicsipeline {
    raw: wgpu::RenderPipeline,
}

impl RawGraphicsipeline {
    #[must_use]
    pub(crate) const fn new(raw: wgpu::RenderPipeline) -> Self {
        Self { raw }
    }
}

impl RawGraphicsipeline {
    #[inline]
    #[must_use]
    pub(crate) const fn raw(&self) -> &wgpu::RenderPipeline {
        &self.raw
    }
}
