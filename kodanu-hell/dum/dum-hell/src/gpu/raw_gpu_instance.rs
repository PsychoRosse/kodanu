#[derive(Debug)]
pub struct RawGpuInstance {
    _instance: wgpu::Instance,
}

impl RawGpuInstance {
    #[must_use]
    pub(crate) const fn new(_instance: wgpu::Instance) -> Self {
        Self { _instance }
    }
}
