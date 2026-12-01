#[derive(Debug)]
pub struct MultiSampleTexture {
    _texture: wgpu::Texture,
    _view: wgpu::TextureView,
    _size: plam::Extent,
    _format: wgpu::TextureFormat,
}

impl MultiSampleTexture {
    pub const DEFAULT_SAMPLE_COUNT: u32 = 1;
}

impl MultiSampleTexture {
    pub(crate) fn _new(
        device: &wgpu::Device,
        _size: plam::Extent,
        _format: wgpu::TextureFormat,
    ) -> Self {
        let _texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("MSAA Texture"),
            size: wgpu::Extent3d {
                width: _size.width(),
                height: _size.height(),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: Self::DEFAULT_SAMPLE_COUNT,
            dimension: wgpu::TextureDimension::D2,
            format: _format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });

        let _view = _texture.create_view(&wgpu::TextureViewDescriptor::default());

        Self {
            _texture,
            _view,
            _size,
            _format,
        }
    }
}

impl MultiSampleTexture {
    #[inline]
    pub(crate) fn _resize(&mut self, device: &wgpu::Device, size: plam::Extent) {
        if self._size == size {
            return;
        }

        *self = Self::_new(device, size, self._format);
    }
}
