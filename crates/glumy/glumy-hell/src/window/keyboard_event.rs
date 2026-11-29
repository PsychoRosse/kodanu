use crate::{Key, KeyStatus};

#[derive(clama::Event, Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
