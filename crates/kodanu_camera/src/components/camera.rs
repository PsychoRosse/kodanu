use crate::Projection;

use {
    clama::Component,
    plam::{Mat4, Mat4Error, SurfaceSize},
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Component, Default, Debug, Clone, Copy)]
pub struct Camera {
    projection: Projection,
}

impl Camera {
    pub fn view_projection_matrix(&self, view_matrix: Mat4) -> Result<Mat4, Mat4Error> {
        self.projection.projection_matrix()? * view_matrix
    }

    pub fn set_aspect_from_surface(&mut self, size: SurfaceSize) {
        let aspect = size.aspect_ratio();

        match &mut self.projection {
            Projection::Perspective(projection) => projection.set_aspect_ratio(aspect),
        }
    }

    pub fn projection_matrix(&self) -> Result<Mat4, Mat4Error> {
        self.projection.projection_matrix()
    }

    #[must_use]
    pub const fn projection(&self) -> Projection {
        self.projection
    }
}

impl From<Projection> for Camera {
    fn from(value: Projection) -> Self {
        Self { projection: value }
    }
}
