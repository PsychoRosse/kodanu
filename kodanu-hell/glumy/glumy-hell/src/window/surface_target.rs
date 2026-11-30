use raw_window_handle::{RawDisplayHandle, RawWindowHandle};

#[derive(Debug, Clone, Copy)]
pub struct SurfaceTarget {
    raw_display: RawDisplayHandle,
    raw_window: RawWindowHandle,
}

impl SurfaceTarget {
    #[must_use]
    pub const fn new(raw_display: RawDisplayHandle, raw_window: RawWindowHandle) -> Self {
        Self {
            raw_display,
            raw_window,
        }
    }
}

impl SurfaceTarget {
    #[must_use]
    pub const fn raw_display(&self) -> raw_window_handle::RawDisplayHandle {
        self.raw_display
    }

    #[must_use]
    pub const fn raw_window(&self) -> raw_window_handle::RawWindowHandle {
        self.raw_window
    }
}
