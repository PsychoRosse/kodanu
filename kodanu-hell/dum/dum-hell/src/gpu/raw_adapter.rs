#[derive(Debug)]
pub struct RawAdapter {
    #[allow(dead_code)]
    adapter: wgpu::Adapter,
}

impl RawAdapter {
    pub(crate) fn new(adapter: wgpu::Adapter) -> Self {
        Self { adapter }
    }
}
