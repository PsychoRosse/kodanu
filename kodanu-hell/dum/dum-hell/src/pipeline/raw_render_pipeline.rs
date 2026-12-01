use crate::{
    RawGlobalBindGroupLayout, RawGraphicsipeline, RawMaterialBindGroupLayout,
    RawObjectBindGroupLayout, RawRenderPipelineLayout, Vertex,
};

#[derive(Debug)]
pub struct RawRenderPipeline {
    pipeline: RawGraphicsipeline,
    global_layout: RawGlobalBindGroupLayout,
    material_layout: RawMaterialBindGroupLayout,
    object_layout: RawObjectBindGroupLayout,
}

impl RawRenderPipeline {
    pub fn new(
        device: &wgpu::Device,
        config: &wgpu::SurfaceConfiguration,
        global_layout: RawGlobalBindGroupLayout,
        material_layout: RawMaterialBindGroupLayout,
        object_layout: RawObjectBindGroupLayout,
    ) -> Self {
        let layout =
            RawRenderPipelineLayout::new(&device, &global_layout, &material_layout, &object_layout);

        let vertex = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Vertex Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../wgsl/vertex.wgsl").into()),
        });

        let fragment = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Fragment Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../wgsl/fragment.wgsl").into()),
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(layout.raw()),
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
            global_layout,
            material_layout,
            object_layout,
        }
    }
}

impl RawRenderPipeline {
    #[inline]
    pub fn raw(&self) -> &wgpu::RenderPipeline {
        &self.pipeline.raw()
    }

    #[inline]
    pub fn global_layout(&self) -> &wgpu::BindGroupLayout {
        &self.global_layout.raw()
    }

    #[inline]
    pub fn material_layout(&self) -> &wgpu::BindGroupLayout {
        &self.material_layout.raw()
    }

    #[inline]
    pub fn object_layout(&self) -> &wgpu::BindGroupLayout {
        &self.object_layout.raw()
    }
}
