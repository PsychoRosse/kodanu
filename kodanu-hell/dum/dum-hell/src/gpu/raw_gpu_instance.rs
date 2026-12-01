#[derive(Debug)]
pub struct RawGpuInstance {
    _instance: wgpu::Instance,
}

impl RawGpuInstance {
    pub(crate) fn new(_instance: wgpu::Instance) -> Self {
        Self { _instance }
    }
}
