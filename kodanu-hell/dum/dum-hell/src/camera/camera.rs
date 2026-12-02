use crate::Projection;

#[derive(clama::Component, Default, Debug, Clone, Copy)]
pub struct Camera {
    projection: Projection,
}

impl Camera {
    #[must_use]
    pub const fn from_projection(projection: Projection) -> Self {
        Self { projection }
    }
}

impl Camera {
    #[inline]
    pub const fn set_aspect_from_surface(&mut self, size: plam::Extent) {
        let aspect = size.aspect_ratio();

        match &mut self.projection {
            Projection::Perspective(projection) => projection.set_aspect_ratio(aspect),
        }
    }
}

impl Camera {
    #[inline]
    #[must_use]
    pub fn view_projection_matrix(&self, view: plam::Mat4) -> plam::Mat4 {
        self.projection.projection_matrix() * view
    }

    #[inline]
    #[must_use]
    pub fn projection_matrix(&self) -> plam::Mat4 {
        self.projection.projection_matrix()
    }

    #[inline]
    #[must_use]
    pub const fn projection(&self) -> Projection {
        self.projection
    }
}
