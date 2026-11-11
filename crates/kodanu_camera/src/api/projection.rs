use crate::PerspectiveProjection;

use plam::{Mat4, Mat4Error};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy)]
pub enum Projection {
    Perspective(PerspectiveProjection),
}

impl Default for Projection {
    fn default() -> Self {
        Self::Perspective(PerspectiveProjection::default())
    }
}

impl Projection {
    pub fn projection_matrix(&self) -> Result<Mat4, Mat4Error> {
        match self {
            Projection::Perspective(projection) => projection.projection_matrix(),
        }
    }
}
