use crate::{
    RawGlobalBindGroupLayout, RawGraphicsipeline, RawMaterialBindGroupLayout,
    RawObjectBindGroupLayout, Vertex,
};

#[derive(Debug)]
pub struct RawRenderPipeline {
    pipeline: RawGraphicsipeline,
    global: RawGlobalBindGroupLayout,
    material: RawMaterialBindGroupLayout,
    object: RawObjectBindGroupLayout,
}

impl RawRenderPipeline {
    #[must_use]
    pub fn new(
        device: &wgpu::Device,
        config: &wgpu::SurfaceConfiguration,
        vertex_source: &str,
        fragment_source: &str,
    ) -> Self {
        let global = RawGlobalBindGroupLayout::new(device);
        let material = RawMaterialBindGroupLayout::new(device);
        let object = RawObjectBindGroupLayout::new(device);

        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Render Pipeline Layout"),
            bind_group_layouts: &[Some(global.raw()), Some(material.raw()), Some(object.raw())],
            immediate_size: 0,
        });

        let vertex = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Vertex Shader"),
            source: wgpu::ShaderSource::Wgsl(vertex_source.into()),
        });

        let fragment = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Fragment Shader"),
            source: wgpu::ShaderSource::Wgsl(fragment_source.into()),
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &vertex,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(Vertex::layout())],
            },
            fragment: Some(wgpu::FragmentState {
                module: &fragment,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 4,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        });

        let pipeline = RawGraphicsipeline::new(pipeline);

        Self {
            pipeline,
            global,
            material,
            object,
        }
    }
}

impl RawRenderPipeline {
    #[inline]
    #[must_use]
    pub const fn raw(&self) -> &wgpu::RenderPipeline {
        &self.pipeline.raw()
    }

    #[inline]
    #[must_use]
    pub const fn global_layout(&self) -> &wgpu::BindGroupLayout {
        &self.global.raw()
    }

    #[inline]
    #[must_use]
    pub const fn material_layout(&self) -> &wgpu::BindGroupLayout {
        &self.material.raw()
    }

    #[inline]
    #[must_use]
    pub const fn object_layout(&self) -> &wgpu::BindGroupLayout {
        &self.object.raw()
    }
}
