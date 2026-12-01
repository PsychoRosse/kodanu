use crate::{KeyboardEvent, MouseEvent, MouseWheelEvent};

#[derive(Debug, Clone, Copy)]
pub enum WindowEvent {
    CloseRequested,
    RedrawRequested,
    SurfaceResized(plam::Extent),
    KeyboardInput(KeyboardEvent),
    MouseInput(MouseEvent),
    PointerMoved(plam::MousePosition),
    MouseWheel(MouseWheelEvent),
}
