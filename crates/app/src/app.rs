use crate::AppError;

use glumy::{
    Application, EventLoopError, Time, WindowApplication, WindowAttributes, WindowEvent,
    WindowEventPlugin, WindowFrontend, WindowHandle, WindowId, WindowResizedEvent,
};

use {
    clama::{Plugin, PluginRegistry, Registry, Scheduler, World, WorldCell},
    dum::RawOrchestrator,
    std::process::exit,
};

#[derive(Default)]
pub struct App {
    plugins: PluginRegistry,
    schduler: Scheduler,
    world: World,
}

impl App {
    pub fn run_from(mut self, attributes: WindowAttributes) -> Result<(), EventLoopError> {
        self.plugins
            .build(WorldCell::from(&mut self.world), &mut self.schduler);

        WindowApplication::new(attributes, self).run()?;

        Ok(())
    }
}

impl App {
    pub fn with_plugin<P: Plugin>(mut self, plugin: P) -> Self {
        self.plugins.with_plugin(plugin);
        self
    }
}

impl Application for App {
    fn start(&mut self, window: &impl WindowFrontend, handle: &impl WindowHandle) {
        if !self.plugins.is_plugin_registered::<WindowEventPlugin>() {
            exit(0)
        }

        let target = handle
            .target()
            .unwrap_or_else(|_| panic!("{}", AppError::TargetHandleCreate));

        let mut orchestrator =
            RawOrchestrator::block_on_new(target.raw_window(), target.raw_display())
                .unwrap_or_else(|_| panic!("{}", AppError::OrschestratorCreate));

        orchestrator.resize(window.size());

        self.world.with_res(orchestrator);
        self.schduler.run_startup(WorldCell::from(&mut self.world));
    }

    #[inline]
    fn event(&mut self, event: WindowEvent, _: WindowId) {
        let cell = WorldCell::from(&mut self.world);

        match event {
            WindowEvent::SurfaceResized(size) => {
                if let Some(event) = cell.get_mut_event::<WindowResizedEvent>() {
                    event.send(WindowResizedEvent::new(size));
                }
            }
            WindowEvent::RedrawRequested => {
                cell.update();

                if let Some(time) = cell.get_res::<Time>() {
                    self.schduler.run_full(cell, time.delta());
                };
            }
            _ => {}
        }
    }
}
