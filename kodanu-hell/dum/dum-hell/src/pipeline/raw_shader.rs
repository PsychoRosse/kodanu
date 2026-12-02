#[derive(Debug, Clone)]
pub struct RawShader {
    _raw: wgpu::ShaderModule,
}

impl RawShader {
    #[must_use]
    pub(crate) const fn new(_raw: wgpu::ShaderModule) -> Self {
        Self { _raw }
    }
}

impl RawShader {
    #[inline]
    #[must_use]
    pub(crate) const fn _raw(&self) -> &wgpu::ShaderModule {
        &self._raw
    }
}
