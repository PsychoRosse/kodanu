use glumy::{
    Application, ApplicationError, EventLoopError, KeyboardEvent, Time, WindowApplication,
    WindowAttributes, WindowEvent, WindowEventPlugin, WindowFrontend, WindowHandle, WindowId,
    WindowResizedEvent,
};

use {
    clama::{Plugin, PluginRegistry, Registry, Scheduler, World, WorldCell},
    dum::RawOrchestrator,
};

#[derive(Default)]
pub struct Kodanu {
    plugins: PluginRegistry,
    schduler: Scheduler,
    world: World,
}

impl Kodanu {
    pub fn run_from(mut self, attributes: WindowAttributes) -> Result<(), EventLoopError> {
        self.plugins
            .build(WorldCell::from(&mut self.world), &mut self.schduler);

        WindowApplication::new(attributes, self).run()?;

        Ok(())
    }
}

impl Kodanu {
    pub fn with_plugin<P: Plugin>(mut self, plugin: P) -> Self {
        self.plugins.with_plugin(plugin);
        self
    }
}

impl Application for Kodanu {
    fn start(
        &mut self,
        window: &impl WindowFrontend,
        handle: &impl WindowHandle,
    ) -> Result<(), ApplicationError> {
        if !self.plugins.is_plugin_registered::<WindowEventPlugin>() {
            return Err(ApplicationError::WindowEventPluginRequired);
        }

        let target = handle
            .target()
            .map_err(|_| ApplicationError::TargetHandleCreate)?;

        let mut orchestrator =
            RawOrchestrator::block_on_new(target.raw_window(), target.raw_display())
                .map_err(|_| ApplicationError::OrchestratorCreate)?;

        orchestrator.resize(window.size());

        self.world.with_res(orchestrator);
        self.schduler.run_startup(WorldCell::from(&mut self.world));

        Ok(())
    }

    #[inline]
    fn event(&mut self, event: WindowEvent, _: WindowId) -> Result<(), ApplicationError> {
        let cell = WorldCell::from(&mut self.world);

        match event {
            WindowEvent::SurfaceResized(size) => {
                cell.get_event_mut_now::<WindowResizedEvent>()
                    .send(WindowResizedEvent::new(size));
            }
            WindowEvent::RedrawRequested => {
                cell.update();

                self.schduler
                    .run_full(cell, cell.get_res_now::<Time>().delta());
            }
            WindowEvent::KeyboardInput(event) => {
                cell.get_event_mut_now::<KeyboardEvent>().send(event);
            }
            _ => {}
        }

        Ok(())
    }
}
