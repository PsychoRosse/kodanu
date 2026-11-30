#[derive(Debug, Clone)]
pub struct RawShader {
    #[allow(dead_code)]
    raw: wgpu::ShaderModule,
}

impl RawShader {
    pub(crate) fn new(raw: wgpu::ShaderModule) -> Self {
        Self { raw }
    }
}

impl RawShader {
    #[inline]
    #[allow(dead_code)]
    pub(crate) fn raw(&self) -> &wgpu::ShaderModule {
        &self.raw
    }
}
