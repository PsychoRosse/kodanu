use {clama::Event, kodanu_macros::Getters, plam::MouseScroll};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Getters, Event, Debug, Clone, Copy, PartialEq)]
pub struct MouseWheelEvent {
    #[getter(copy, must_use)]
    scroll: MouseScroll,
}

impl From<MouseScroll> for MouseWheelEvent {
    #[inline]
    fn from(value: MouseScroll) -> Self {
        Self { scroll: value }
    }
}
