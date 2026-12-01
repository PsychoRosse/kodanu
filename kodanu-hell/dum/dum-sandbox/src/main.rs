fn main() -> Result<(), glumy::EventLoopError> {
    DumApp::default().run()
}

#[derive(Default)]
struct DumApp {
    orchest: Option<dum::RawOrchestrator>,
}

impl DumApp {
    pub fn run(self) -> Result<(), glumy::EventLoopError> {
        glumy::WindowApplication::new(glumy::WindowAttributes::default(), self).run()
    }
}

impl glumy::Application for DumApp {
    fn start(
        &mut self,
        window: &impl glumy::WindowFrontend,
        handle: &impl glumy::WindowHandle,
    ) -> Result<(), glumy::ApplicationError> {
        let target = handle.target().unwrap();

        let mut orchest =
            dum::RawOrchestrator::block_on_new(target.raw_window(), target.raw_display()).unwrap();

        orchest.resize(window.size());

        self.orchest = Some(orchest);

        Ok(())
    }

    fn event(
        &mut self,
        event: glumy::WindowEvent,
        _: glumy::WindowId,
    ) -> Result<(), glumy::ApplicationError> {
        let Some(orchest) = &mut self.orchest else {
            return Ok(());
        };

        match event {
            glumy::WindowEvent::SurfaceResized(extent) => {
                orchest.resize(extent);
            }
            glumy::WindowEvent::RedrawRequested => {
                if let Ok(mut frame) = orchest.begin_frame() {
                    frame.render_pass(
                        dum::DrawPassDescriptor {
                            color: dum::Color::BLACK,
                        },
                        |_pass| {},
                    );

                    orchest.end_frame(frame);
                }
            }
            _ => {}
        }

        Ok(())
    }
}
