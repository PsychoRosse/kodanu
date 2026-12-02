use crate::Color;

#[derive(Debug, Clone)]
pub struct Material {
    color: Color,
}

impl Material {
    pub const fn new(color: Color) -> Self {
        Self { color }
    }
}

impl Material {
    #[inline]
    #[must_use]
    pub const fn color(&self) -> Color {
        self.color
    }

    #[inline]
    #[must_use]
    pub const fn color_value(&self) -> [f32; 4] {
        self.color.value()
    }
}
