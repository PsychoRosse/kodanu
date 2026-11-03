use {clama::Component, kodanu::math::Vec3};

#[derive(Component, Default, Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Velocity {
    pub linear: Vec3,
}

impl Velocity {
    pub const BASE_GRAVITY: f32 = 14.81;
}

impl Velocity {
    #[must_use]
    pub const fn new(linear: Vec3) -> Self {
        Self { linear }
    }
}
