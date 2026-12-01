#[derive(Debug)]
pub struct RawAdapter {
    _adapter: wgpu::Adapter,
}

impl RawAdapter {
    pub(crate) fn new(_adapter: wgpu::Adapter) -> Self {
        Self { _adapter }
    }
}
