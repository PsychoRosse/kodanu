use {clama::Event, plam::MousePosition};

#[derive(Event, Debug)]
pub struct MousePositionEvent {
    position: MousePosition,
}

impl MousePositionEvent {
    pub fn new(position: MousePosition) -> Self {
        Self { position }
    }
}

impl MousePositionEvent {
    pub fn position(&self) -> MousePosition {
        self.position
    }
}
