use crate::{
    Application, EventLoopError, WindowAttributes, WindowBackend, WindowError, WindowEvent,
    WindowFrontend, WindowId, WinitEventConverter,
};

use winit::{application, event, event_loop, window};

#[derive(Debug)]
pub struct WindowApplication<A: Application> {
    application: A,
    window: Option<WindowBackend>,
    attributes: WindowAttributes,
}

impl<A: Application> WindowApplication<A> {
    pub fn new(attributes: WindowAttributes, application: A) -> Self {
        Self {
            application,
            window: None,
            attributes,
        }
    }
}

impl<A: Application> WindowApplication<A> {
    pub fn run(self) -> Result<(), EventLoopError> {
        let event_loop =
            event_loop::EventLoop::new().map_err(|_| EventLoopError::EventLoopCreation)?;

        event_loop
            .run_app(self)
            .map_err(|_| EventLoopError::EventLoopRun)?;

        Ok(())
    }
}

impl<A: Application> application::ApplicationHandler for WindowApplication<A> {
    #[inline(always)]
    fn window_event(
        &mut self,
        event_loop: &dyn event_loop::ActiveEventLoop,
        window_id: window::WindowId,
        window_event: event::WindowEvent,
    ) {
        let Some(window) = &self.window else { return };

        let Some(event) = WinitEventConverter::from(window_event) else {
            return;
        };

        if self
            .application
            .event(event, WindowId::new(window_id.into_raw()))
            .is_err()
        {
            event_loop.exit();
            return;
        }

        if let WindowEvent::CloseRequested = event {
            event_loop.exit();
            return;
        }

        window.redraw();
    }

    #[inline(always)]
    fn about_to_wait(&mut self, event_loop: &dyn event_loop::ActiveEventLoop) {
        if self.application.tick().is_err() {
            event_loop.exit();
            return;
        }
    }

    fn can_create_surfaces(&mut self, event_loop: &dyn event_loop::ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let window = event_loop
            .create_window(WindowAttributes::from_winit_attributes(&self.attributes))
            .unwrap_or_else(|_| panic!("{}", WindowError::WindowCreation));

        let window = WindowBackend::from_box_winit_to_arc(window);

        if self.application.start(&window, &window).is_err() {
            event_loop.exit();
            return;
        }

        self.window = Some(window)
    }

    fn resumed(&mut self, _: &dyn event_loop::ActiveEventLoop) {}
}
