use {clama::Event, plam::Extent};

#[derive(Event, Debug, Clone, Copy)]
pub struct WindowResizedEvent {
    size: Extent,
}

impl WindowResizedEvent {
    pub fn new(size: Extent) -> Self {
        Self { size }
    }

    pub fn size(&self) -> Extent {
        self.size
    }
}
