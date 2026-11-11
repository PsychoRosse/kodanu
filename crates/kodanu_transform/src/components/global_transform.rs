use crate::{Transform, TransformError};

use {
    clama::Component,
    plam::{Mat4, Vec3},
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct GlobalTransform {
    matrix: Mat4,
}

impl GlobalTransform {
    pub const IDENTITY: Self = Self {
        matrix: Mat4::IDENTITY,
    };
}

impl Default for GlobalTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl GlobalTransform {
    #[must_use]
    pub const fn from_matrix(matrix: Mat4) -> Self {
        Self { matrix }
    }

    pub fn from_transform(transform: &Transform) -> Result<Self, TransformError> {
        Ok(Self::from_matrix(
            transform.matrix_from_scale_rotation_translation()?,
        ))
    }

    pub fn from_parent(parent: &Self, local: &Transform) -> Result<Self, TransformError> {
        Ok(Self::from_matrix(
            (parent.matrix * local.matrix_from_scale_rotation_translation()?)?,
        ))
    }

    #[must_use]
    pub const fn matrix(&self) -> Mat4 {
        self.matrix
    }

    pub fn inverse_matrix(&self) -> Result<Mat4, TransformError> {
        Ok(self.matrix.inverse()?)
    }

    #[must_use]
    pub fn try_inverse_matrix(&self) -> Option<Mat4> {
        self.inverse_matrix().ok()
    }

    pub fn transform_point(&self, point: Vec3) -> Result<Vec3, TransformError> {
        Ok(self.matrix.transform_point3(point)?)
    }

    #[must_use]
    pub fn try_transform_point(&self, point: Vec3) -> Option<Vec3> {
        self.transform_point(point).ok()
    }

    #[must_use]
    pub fn try_world_to_local(&self, point: Vec3) -> Option<Vec3> {
        let inverse = self.matrix.inverse().ok()?;
        inverse.transform_point3(point).ok()
    }

    pub fn position(&self) -> Result<Vec3, TransformError> {
        self.transform_point(Vec3::ZERO)
    }
}
