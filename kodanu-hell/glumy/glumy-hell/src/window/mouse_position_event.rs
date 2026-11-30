use {clama::Event, plam::MousePosition};

#[derive(Event, Debug, Clone, Copy)]
pub struct MousePositionEvent {
    position: MousePosition,
}

impl MousePositionEvent {
    #[inline]
    #[must_use]
    pub fn new(position: MousePosition) -> Self {
        Self { position }
    }
}

impl MousePositionEvent {
    #[inline]
    #[must_use]
    pub fn position(&self) -> MousePosition {
        self.position
    }
}
