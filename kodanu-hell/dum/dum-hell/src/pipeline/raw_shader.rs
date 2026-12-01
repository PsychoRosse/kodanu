#[derive(Debug, Clone)]
pub struct RawShader {
    _raw: wgpu::ShaderModule,
}

impl RawShader {
    pub(crate) fn new(_raw: wgpu::ShaderModule) -> Self {
        Self { _raw }
    }
}

impl RawShader {
    #[inline]
    #[must_use]
    pub(crate) fn _raw(&self) -> &wgpu::ShaderModule {
        &self._raw
    }
}
