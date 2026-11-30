#[derive(Debug)]
pub struct RawGpuInstance {
    #[allow(dead_code)]
    instance: wgpu::Instance,
}

impl RawGpuInstance {
    pub(crate) fn new(instance: wgpu::Instance) -> Self {
        Self { instance }
    }
}
