use crate::MultiSampleTexture;

#[derive(Debug)]
pub struct DepthBufferTexture {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    size: plam::Extent,
}

impl DepthBufferTexture {
    pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
}

impl DepthBufferTexture {
    #[must_use]
    pub(crate) fn new(device: &wgpu::Device, size: plam::Extent) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Depth Buffer Texture"),
            size: wgpu::Extent3d {
                width: size.width(),
                height: size.height(),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: MultiSampleTexture::DEFAULT_SAMPLE_COUNT,
            dimension: wgpu::TextureDimension::D2,
            format: Self::FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        Self {
            texture,
            view,
            size,
        }
    }
}

impl DepthBufferTexture {
    #[inline]
    #[must_use]
    pub const fn texture(&self) -> &wgpu::Texture {
        &self.texture
    }

    #[inline]
    #[must_use]
    pub const fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    #[inline]
    pub(crate) fn resize(&mut self, device: &wgpu::Device, size: plam::Extent) {
        if self.size == size {
            return;
        }

        *self = Self::new(device, size);
    }
}
