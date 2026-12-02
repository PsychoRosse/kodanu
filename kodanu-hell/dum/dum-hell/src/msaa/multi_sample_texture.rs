#[derive(Debug)]
pub struct MultiSampleTexture {
    _texture: wgpu::Texture,
    view: wgpu::TextureView,
    format: wgpu::TextureFormat,
    size: plam::Extent,
}

impl MultiSampleTexture {
    pub const DEFAULT_SAMPLE_COUNT: u32 = 4;
}

impl MultiSampleTexture {
    #[must_use]
    pub(crate) fn new(
        device: &wgpu::Device,
        size: plam::Extent,
        format: wgpu::TextureFormat,
    ) -> Self {
        let _texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Msaa Texture"),
            size: wgpu::Extent3d {
                width: size.width(),
                height: size.height(),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: Self::DEFAULT_SAMPLE_COUNT,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });

        let view = _texture.create_view(&wgpu::TextureViewDescriptor::default());

        Self {
            _texture,
            view,
            size,
            format,
        }
    }
}

impl MultiSampleTexture {
    #[inline]
    pub(crate) fn resize(&mut self, device: &wgpu::Device, size: plam::Extent) {
        if self.size == size {
            return;
        }

        *self = Self::new(device, size, self.format);
    }

    #[inline]
    #[must_use]
    pub(crate) const fn view(&self) -> &wgpu::TextureView {
        &self.view
    }
}
