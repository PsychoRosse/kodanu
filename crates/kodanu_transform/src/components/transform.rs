use crate::{Space, TransformError};

use {
    clama::Component,
    plam::{Mat4, Quat, Vec3},
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self::new(Vec3::ZERO, Quat::IDENTITY, Vec3::ONE)
    }
}

impl Transform {
    #[must_use]
    pub const fn new(position: Vec3, rotation: Quat, scale: Vec3) -> Self {
        Self {
            position,
            rotation,
            scale,
        }
    }

    #[must_use]
    pub fn try_new(position: Vec3, rotation: Quat, scale: Vec3) -> Option<Self> {
        if !position.is_finite() || !scale.is_finite() {
            return None;
        }

        let rotation = rotation.normalize().ok()?;

        Some(Self {
            position,
            rotation,
            scale,
        })
    }
}

impl Transform {
    #[inline]
    pub fn matrix_from_scale_rotation_translation(&self) -> Result<Mat4, TransformError> {
        Ok(Mat4::from_scale_rotation_translation(
            self.scale,
            self.rotation,
            self.position,
        )?)
    }

    #[inline]
    pub fn inverse_matrix(&self) -> Result<Mat4, TransformError> {
        Ok(self.matrix_from_scale_rotation_translation()?.inverse()?)
    }

    #[inline]
    pub fn try_inverse_matrix(&self) -> Option<Mat4> {
        self.inverse_matrix().ok()
    }

    #[inline]
    pub fn transform_point(&self, point: Vec3) -> Result<Vec3, TransformError> {
        let scaled = (point * self.scale)?;
        let rotated = self.rotation.rotate_vec3(scaled)?;

        Ok((self.position + rotated)?)
    }

    #[inline]
    pub fn try_transform_point(&self, point: Vec3) -> Option<Vec3> {
        self.transform_point(point).ok()
    }

    #[inline]
    pub const fn try_set_position(&mut self, position: Vec3) -> bool {
        if !position.is_finite() {
            return false;
        }

        self.position = position;

        true
    }

    #[inline]
    pub fn try_set_rotation(&mut self, rotation: Quat) -> bool {
        let Ok(rotation) = rotation.normalize() else {
            return false;
        };

        self.rotation = rotation;

        true
    }

    #[inline]
    pub const fn set_position_and_rotation(&mut self, position: Vec3, rotation: Quat) {
        self.position = position;
        self.rotation = rotation;
    }

    #[inline]
    pub fn try_set_position_and_rotation(&mut self, position: Vec3, rotation: Quat) -> bool {
        if !position.is_finite() || !rotation.is_finite() {
            return false;
        }

        let Ok(rotation) = rotation.normalize() else {
            return false;
        };

        self.set_position_and_rotation(position, rotation);

        true
    }

    #[inline]
    pub const fn try_set_scale(&mut self, scale: Vec3) -> bool {
        if !scale.is_finite() {
            return false;
        }

        self.scale = scale;

        true
    }
}

impl Transform {
    #[inline]
    pub fn forward(&self) -> Result<Vec3, TransformError> {
        Ok(self.rotation.rotate_vec3(Vec3::FORWARD)?)
    }

    #[inline]
    pub fn try_forward(&self) -> Option<Vec3> {
        self.forward().ok()
    }

    #[inline]
    pub fn backward(&self) -> Result<Vec3, TransformError> {
        Ok(self.rotation.rotate_vec3(Vec3::BACKWARD)?)
    }

    #[inline]
    pub fn try_backward(&self) -> Option<Vec3> {
        self.backward().ok()
    }

    #[inline]
    pub fn right(&self) -> Result<Vec3, TransformError> {
        Ok(self.rotation.rotate_vec3(Vec3::RIGHT)?)
    }

    #[inline]
    pub fn try_right(&self) -> Option<Vec3> {
        self.right().ok()
    }

    #[inline]
    pub fn left(&self) -> Result<Vec3, TransformError> {
        Ok(self.rotation.rotate_vec3(Vec3::LEFT)?)
    }

    #[inline]
    pub fn try_left(&self) -> Option<Vec3> {
        self.left().ok()
    }

    #[inline]
    pub fn up(&self) -> Result<Vec3, TransformError> {
        Ok(self.rotation.rotate_vec3(Vec3::UP)?)
    }

    #[inline]
    pub fn try_up(&self) -> Option<Vec3> {
        self.up().ok()
    }

    #[inline]
    pub fn down(&self) -> Result<Vec3, TransformError> {
        Ok(self.rotation.rotate_vec3(Vec3::DOWN)?)
    }

    #[inline]
    pub fn try_down(&self) -> Option<Vec3> {
        self.down().ok()
    }
}

impl Transform {
    #[inline]
    pub fn translate(&mut self, translation: Vec3, space: Space) -> Result<(), TransformError> {
        self.try_translate(translation, space)
    }

    #[inline]
    pub fn try_translate(&mut self, translation: Vec3, space: Space) -> Result<(), TransformError> {
        if !translation.is_finite() {
            return Err(TransformError::NonFiniteTranslation);
        }

        let position = match space {
            Space::Global => (self.position + translation)?,
            Space::Local => {
                let Ok(rotation) = self.rotation.normalize() else {
                    return Err(TransformError::InvalidRotation);
                };

                (self.position + rotation.rotate_vec3(translation)?)?
            }
        };

        if !position.is_finite() {
            return Err(TransformError::NonFinitePosition);
        }

        self.position = position;

        Ok(())
    }

    #[inline]
    pub fn rotate(&mut self, axis: Vec3, angle: f32, space: Space) -> Result<(), TransformError> {
        self.try_rotate(axis, angle, space)
    }

    #[inline]
    pub fn try_rotate(
        &mut self,
        axis: Vec3,
        angle: f32,
        space: Space,
    ) -> Result<(), TransformError> {
        if !axis.is_finite() {
            return Err(TransformError::NonFiniteAxis);
        }

        if !angle.is_finite() {
            return Err(TransformError::NonFiniteAngle);
        }

        let Ok(axis) = axis.normalize() else {
            return Err(TransformError::ZeroAxis);
        };

        if !self.rotation.is_finite() {
            return Err(TransformError::InvalidRotation);
        }

        let delta = Quat::from_axis_angle(axis, angle)?;

        let rotation = match space {
            Space::Global => (delta * self.rotation)?,
            Space::Local => (self.rotation * delta)?,
        };

        let Ok(rotation) = rotation.normalize() else {
            return Err(TransformError::InvalidRotation);
        };

        self.rotation = rotation;

        Ok(())
    }
}

impl Transform {
    #[must_use]
    pub const fn from_position(position: Vec3) -> Self {
        Self::new(position, Quat::IDENTITY, Vec3::ONE)
    }

    #[must_use]
    pub fn try_from_position(position: Vec3) -> Option<Self> {
        Self::try_new(position, Quat::IDENTITY, Vec3::ONE)
    }

    #[must_use]
    pub const fn from_rotation(rotation: Quat) -> Self {
        Self::new(Vec3::ZERO, rotation, Vec3::ONE)
    }

    #[must_use]
    pub fn try_from_rotation(rotation: Quat) -> Option<Self> {
        Self::try_new(Vec3::ZERO, rotation, Vec3::ONE)
    }

    #[must_use]
    pub const fn from_scale(scale: Vec3) -> Self {
        Self::new(Vec3::ZERO, Quat::IDENTITY, scale)
    }

    #[must_use]
    pub fn try_from_scale(scale: Vec3) -> Option<Self> {
        Self::try_new(Vec3::ZERO, Quat::IDENTITY, scale)
    }

    #[must_use]
    pub const fn from_position_rotation(position: Vec3, rotation: Quat) -> Self {
        Self::new(position, rotation, Vec3::ONE)
    }

    #[must_use]
    pub fn try_from_position_rotation(position: Vec3, rotation: Quat) -> Option<Self> {
        Self::try_new(position, rotation, Vec3::ONE)
    }
}
