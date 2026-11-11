use kodanu_window::{
    Application, Closing, EventLoopError, KeyboardEvent, MouseEvent, MouseWheelEvent, Redrawing,
    WindowApplication, WindowAttributes, WindowEvent, WindowFrontend, WindowHandle, WindowId,
};

use {
    clama::{Plugin, PluginRegistry, Registry, Scheduler, World, WorldCell},
    kodanu_graphics::{Backend, Instance, InstanceDescriptor},
    plam::{MousePosition, SurfaceSize},
    kodanu_plugins::DevPlugins,
    kodanu_time::Time,
};

use {pollster::block_on, std::process::exit};

#[derive(Default)]
pub struct App {
    plugins: PluginRegistry,
    schduler: Scheduler,
    world: World,
}

impl App {
    pub fn run_from(mut self, attr: WindowAttributes) -> Result<(), EventLoopError> {
        self.plugins
            .build(WorldCell::from(&mut self.world), &mut self.schduler);

        WindowApplication::new(attr, self).run()?;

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
        let descriptor =
            InstanceDescriptor::with(Backend::default(), handle.target().unwrap(), window.size());

        self.world.with_res(block_on(Instance::new(descriptor)));

        self.schduler.run_startup(WorldCell::from(&mut self.world));

        if !self.plugins.is_plugin_registered::<DevPlugins>() {
            exit(0)
        }
    }

    #[inline]
    fn event(&mut self, event: WindowEvent, _: WindowId) {
        let cell = WorldCell::from(&mut self.world);

        match event {
            WindowEvent::CloseRequested => {
                cell.get_event_mut_now::<Closing>().send(Closing);
            }
            WindowEvent::RedrawRequested => {
                cell.get_event_mut_now::<Redrawing>().send(Redrawing);

                cell.update();

                self.schduler
                    .run_full(cell, cell.get_res_now::<Time>().delta());
            }
            WindowEvent::SurfaceResized(size) => {
                cell.get_event_mut_now::<SurfaceSize>().send(size);
            }
            WindowEvent::KeyboardInput(event) => {
                cell.get_event_mut_now::<KeyboardEvent>().send(event);
            }
            WindowEvent::MouseInput(event) => {
                cell.get_event_mut_now::<MouseEvent>().send(event);
            }
            WindowEvent::PointerMoved(position) => {
                cell.get_event_mut_now::<MousePosition>().send(position);
            }
            WindowEvent::MouseWheel(delta) => {
                cell.get_event_mut_now::<MouseWheelEvent>().send(delta);
            }
            _ => {}
        }
    }
}
