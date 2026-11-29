use crate::{KeyboardEvent, MouseEvent, MouseWheelEvent};

use plam::{Extent, MousePosition};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WindowEvent {
    CloseRequested,
    RedrawRequested,
    SurfaceResized(Extent),
    KeyboardInput(KeyboardEvent),
    MouseInput(MouseEvent),
    PointerMoved(MousePosition),
    MouseWheel(MouseWheelEvent),
}
