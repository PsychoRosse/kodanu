use crate::{Material, MaterialUniform, RawGraphicsDevice, RawRenderPipeline, Shader};

use wgpu::util::DeviceExt;

#[derive(Debug)]
pub struct RawGpuMaterial {
    buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    pipeline: RawRenderPipeline,
}

impl RawGpuMaterial {
    #[inline]
    #[must_use]
    pub fn new(
        device: &wgpu::Device,
        config: &wgpu::SurfaceConfiguration,
        material: &Material,
        shader: &Shader,
    ) -> Self {
        let pipeline = RawRenderPipeline::new(device, config, shader.vertex(), shader.fragment());

        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Material Buffer"),
            contents: bytemuck::bytes_of(&MaterialUniform::from_material(material)),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Material Bind Group"),
            layout: pipeline.material_layout(),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });

        Self {
            buffer,
            bind_group,
            pipeline,
        }
    }
}

impl RawGpuMaterial {
    #[inline]
    #[must_use]
    pub const fn buffer(&self) -> &wgpu::Buffer {
        &self.buffer
    }

    #[inline]
    #[must_use]
    pub const fn bind_group(&self) -> &wgpu::BindGroup {
        &self.bind_group
    }

    #[inline]
    #[must_use]
    pub const fn pipeline(&self) -> &RawRenderPipeline {
        &self.pipeline
    }

    #[inline]
    pub fn update(&self, device: &RawGraphicsDevice, material: &Material) {
        device.write_buffer(
            &self.buffer,
            std::slice::from_ref(&MaterialUniform::from_material(material)),
        );
    }
}
