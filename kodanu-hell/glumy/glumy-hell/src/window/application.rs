use crate::{ApplicationError, WindowEvent, WindowFrontend, WindowHandle, WindowId};

#[allow(unused_variables)]
pub trait Application: 'static {
    fn start(
        &mut self,
        window: &impl WindowFrontend,
        handle: &impl WindowHandle,
    ) -> Result<(), ApplicationError> {
        Ok(())
    }

    fn event(&mut self, event: WindowEvent, id: WindowId) -> Result<(), ApplicationError> {
        Ok(())
    }

    fn tick(&mut self) -> Result<(), ApplicationError> {
        Ok(())
    }
}
