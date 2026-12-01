use crate::{
    DepthBufferTexture, FrameError, Material, Mesh, MultiSampleTexture, OrchestratorError,
    RawAdapter, RawFrame, RawGlobalBindGroupLayout, RawGpuCamera, RawGpuInstance, RawGpuMaterial,
    RawGpuMesh, RawGpuModel, RawGraphicsDevice, RawMaterialBindGroupLayout,
    RawObjectBindGroupLayout, RawRenderPipeline, RawShader, RawWindowSurface, RenderTarget,
};

#[derive(clama::Resource)]
pub struct RawOrchestrator {
    surface: RawWindowSurface,
    _instance: RawGpuInstance,
    _adapter: RawAdapter,
    device: RawGraphicsDevice,
    pipeline: RawRenderPipeline,
    target: RenderTarget,
}

impl RawOrchestrator {
    pub fn block_on_new(
        raw_window_handle: raw_window_handle::RawWindowHandle,
        raw_display_handle: raw_window_handle::RawDisplayHandle,
    ) -> Result<RawOrchestrator, OrchestratorError> {
        pollster::block_on(Self::new(raw_window_handle, raw_display_handle))
    }

    pub async fn new(
        raw_window_handle: raw_window_handle::RawWindowHandle,
        raw_display_handle: raw_window_handle::RawDisplayHandle,
    ) -> Result<Self, OrchestratorError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN | wgpu::Backends::METAL,
            flags: wgpu::InstanceFlags::default(),
            memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
            backend_options: wgpu::BackendOptions::default(),
            display: None,
        });

        let surface = unsafe {
            instance
                .create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
                    raw_display_handle: Some(raw_display_handle),
                    raw_window_handle,
                })
                .map_err(|_| OrchestratorError::SurfaceCreate)?
        };

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                force_fallback_adapter: false,
                compatible_surface: Some(&surface),
                apply_limit_buckets: false,
            })
            .await
            .map_err(|_| OrchestratorError::AdapterRequest)?;

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("Graphics Device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                memory_hints: wgpu::MemoryHints::default(),
                trace: wgpu::Trace::Off,
            })
            .await
            .map_err(|_| OrchestratorError::DeviceRequest)?;

        let config = surface
            .get_default_config(
                &adapter,
                plam::Extent::hd().width(),
                plam::Extent::hd().height(),
            )
            .ok_or(OrchestratorError::GetDefaultConfig)?;

        surface.configure(&device, &config);

        let target = RenderTarget::new(
            DepthBufferTexture::new(&device, plam::Extent::hd()),
            MultiSampleTexture::new(&device, plam::Extent::hd(), config.format),
        );

        let global = RawGlobalBindGroupLayout::new(&device);
        let material = RawMaterialBindGroupLayout::new(&device);
        let object = RawObjectBindGroupLayout::new(&device);
        let pipeline = RawRenderPipeline::new(&device, &config, global, material, object);

        let instance = RawGpuInstance::new(instance);
        let adapter = RawAdapter::new(adapter);
        let device = RawGraphicsDevice::new(device, queue);
        let surface = RawWindowSurface::new(surface, config);

        Ok(Self {
            surface,
            _instance: instance,
            _adapter: adapter,
            device,
            pipeline,
            target,
        })
    }
}

impl RawOrchestrator {
    #[inline]
    pub(crate) fn _write_buffer<T: bytemuck::Pod + bytemuck::Zeroable>(
        &self,
        buffer: &wgpu::Buffer,
        data: &[T],
    ) {
        self.device.write_buffer(buffer, data);
    }

    #[inline]
    pub fn update_render_target(&mut self, size: plam::Extent) {
        self.target.resize(&self.device.get(), size);
    }

    #[inline]
    pub fn device(&self) -> &RawGraphicsDevice {
        &self.device
    }

    #[inline]
    pub fn begin_frame(&self) -> Result<RawFrame<'_>, FrameError> {
        let (output, suboptimal) = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => (frame, false),

            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => (frame, true),

            wgpu::CurrentSurfaceTexture::Timeout => {
                return Err(FrameError::Timeout);
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                return Err(FrameError::Outdated);
            }
            wgpu::CurrentSurfaceTexture::Occluded => {
                return Err(FrameError::Occluded);
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                return Err(FrameError::Lost);
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err(FrameError::Validation);
            }
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let encoder = self.device.create_encoder();

        Ok(RawFrame::new(
            output,
            view,
            encoder,
            &self.pipeline,
            &self.target.depth(),
            &self.target.msaa(),
            suboptimal,
        ))
    }

    #[inline]
    pub fn end_frame(&self, frame: RawFrame) {
        let suboptimal = frame.is_suboptimal();

        let (texture, encoder) = frame.take_output_encoder();

        self.device.present(texture, encoder);

        if suboptimal {
            self.reconfigure();
        }
    }

    #[inline]
    pub fn resize(&mut self, size: plam::Extent) {
        self.surface.set_size(size);
        self.surface.reconfigure(self.device.get());
    }

    #[inline]
    pub fn reconfigure(&self) {
        self.surface.reconfigure(self.device.get());
    }

    #[inline]
    pub fn create_shader(&self, label: Option<&str>, path: &str) -> RawShader {
        self.device.create_shader(label, path)
    }

    #[inline]
    pub fn create_gpu_mesh(&self, mesh: &Mesh) -> RawGpuMesh {
        self.device.create_gpu_mesh(mesh)
    }

    #[inline]
    pub fn create_gpu_model(&self, mat4: plam::Mat4) -> RawGpuModel {
        self.device
            .create_gpu_model(mat4, &self.pipeline.object_layout())
    }

    #[inline]
    pub fn create_gpu_material(&self, material: &Material) -> RawGpuMaterial {
        self.device
            .create_gpu_material(material, &self.pipeline.material_layout())
    }

    #[inline]
    pub fn create_gpu_camera(&self, mat4: plam::Mat4) -> RawGpuCamera {
        self.device
            .create_gpu_camera(mat4, &self.pipeline.global_layout())
    }
}
