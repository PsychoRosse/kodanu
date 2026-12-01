use crate::{
    CloseEvent, KeyboardEvent, MouseEvent, MousePositionEvent, MouseWheelEvent, RedrawEvent,
    WindowResizedEvent,
};

pub struct WindowEventPlugin;

impl clama::Plugin for WindowEventPlugin {
    fn build(&self, registry: &mut impl clama::Registry) {
        registry
            .with_event(clama::EventBuffer::<CloseEvent>::default())
            .with_event(clama::EventBuffer::<RedrawEvent>::default())
            .with_event(clama::EventBuffer::<WindowResizedEvent>::default());

        registry
            .with_event(clama::EventBuffer::<KeyboardEvent>::default())
            .with_event(clama::EventBuffer::<MouseEvent>::default())
            .with_event(clama::EventBuffer::<MousePositionEvent>::default())
            .with_event(clama::EventBuffer::<MouseWheelEvent>::default());
    }
}
