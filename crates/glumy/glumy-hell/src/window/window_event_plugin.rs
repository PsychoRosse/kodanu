use crate::{
    CloseEvent, KeyboardEvent, MouseEvent, MousePositionEvent, MouseWheelEvent, RedrawEvent,
    WindowResizedEvent,
};

pub use clama::{EventBuffer, Plugin, Registry};

pub struct WindowEventPlugin;

impl Plugin for WindowEventPlugin {
    fn build(&self, registry: &mut impl Registry) {
        registry
            .with_event(EventBuffer::<CloseEvent>::default())
            .with_event(EventBuffer::<RedrawEvent>::default())
            .with_event(EventBuffer::<WindowResizedEvent>::default());

        registry
            .with_event(EventBuffer::<KeyboardEvent>::default())
            .with_event(EventBuffer::<MouseEvent>::default())
            .with_event(EventBuffer::<MousePositionEvent>::default())
            .with_event(EventBuffer::<MouseWheelEvent>::default());
    }
}
