#[derive(clama::Event, Debug, Clone, Copy)]
pub struct MousePositionEvent {
    position: plam::MousePosition,
}

impl MousePositionEvent {
    #[inline]
    #[must_use]
    pub fn new(position: plam::MousePosition) -> Self {
        Self { position }
    }
}

impl MousePositionEvent {
    #[inline]
    #[must_use]
    pub fn position(&self) -> plam::MousePosition {
        self.position
    }
}
