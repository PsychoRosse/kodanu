use clama::Event;

#[derive(Event, Debug, Clone, Copy)]
pub struct MouseWheelEvent {
    scroll: plam::MouseScroll,
}

impl MouseWheelEvent {
    #[inline]
    #[must_use]
    pub fn from_mouse_scroll(scroll: plam::MouseScroll) -> Self {
        Self { scroll: scroll }
    }

    #[inline]
    #[must_use]
    pub const fn scroll(&self) -> plam::MouseScroll {
        self.scroll
    }
}
