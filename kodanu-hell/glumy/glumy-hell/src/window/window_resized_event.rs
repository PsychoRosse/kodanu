#[derive(clama::Event, Debug, Clone, Copy)]
pub struct WindowResizedEvent {
    size: plam::Extent,
}

impl WindowResizedEvent {
    #[inline]
    #[must_use]
    pub fn new(size: plam::Extent) -> Self {
        Self { size }
    }
}

impl WindowResizedEvent {
    #[inline]
    #[must_use]
    pub fn size(&self) -> plam::Extent {
        self.size
    }
}
