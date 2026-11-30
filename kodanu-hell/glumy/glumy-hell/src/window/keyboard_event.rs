use crate::{Key, KeyStatus};

use clama::Event;

#[derive(Event, Debug, Clone, Copy)]
pub struct KeyboardEvent {
    key: Key,
    state: KeyStatus,
}

impl KeyboardEvent {
    #[inline]
    #[must_use]
    pub const fn new(key: Key, state: KeyStatus) -> Self {
        Self { key, state }
    }
}

impl KeyboardEvent {
    #[inline]
    #[must_use]
    pub const fn key(&self) -> Key {
        self.key
    }

    #[inline]
    #[must_use]
    pub const fn state(&self) -> KeyStatus {
        self.state
    }
}
