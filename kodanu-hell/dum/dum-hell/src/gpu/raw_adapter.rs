#[derive(Debug)]
pub struct RawAdapter {
    _adapter: wgpu::Adapter,
}

impl RawAdapter {
    #[must_use]
    pub(crate) const fn new(_adapter: wgpu::Adapter) -> Self {
        Self { _adapter }
    }
}
