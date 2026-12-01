use crate::MultiSampleTexture;

#[derive(Debug)]
pub struct DepthBufferTexture {
    _texture: wgpu::Texture,
    _view: wgpu::TextureView,
    _size: plam::Extent,
}

impl DepthBufferTexture {
    pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
}

impl DepthBufferTexture {
    pub(crate) fn new(device: &wgpu::Device, _size: plam::Extent) -> Self {
        let _texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Depth Buffer Texture"),
            size: wgpu::Extent3d {
                width: _size.width(),
                height: _size.height(),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: MultiSampleTexture::DEFAULT_SAMPLE_COUNT,
            dimension: wgpu::TextureDimension::D2,
            format: Self::FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });

        let _view = _texture.create_view(&wgpu::TextureViewDescriptor::default());

        Self {
            _texture,
            _view,
            _size,
        }
    }
}

impl DepthBufferTexture {
    #[inline]
    pub fn texture(&self) -> &wgpu::Texture {
        &self._texture
    }

    #[inline]
    pub fn view(&self) -> &wgpu::TextureView {
        &self._view
    }

    #[inline]
    pub(crate) fn _resize(&mut self, device: &wgpu::Device, size: plam::Extent) {
        if self._size == size {
            return;
        }

        *self = Self::new(device, size);
    }
}
