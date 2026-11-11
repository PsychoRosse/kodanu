use thiserror::Error;

use plam::{Mat4Error, QuatError, Vec3Error};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformError {
    #[error("Translation contains non-finite values")]
    NonFiniteTranslation,
    #[error("Rotation axis contains non-finite values")]
    NonFinitePosition,
    #[error("Translation contains non-finite values")]
    NonFiniteAxis,
    #[error("Rotation axis must be non-zero")]
    ZeroAxis,
    #[error("Rotation angle is not finite")]
    NonFiniteAngle,
    #[error("Rotation quaternion is invalid")]
    InvalidRotation,
    #[error(transparent)]
    Vector(#[from] Vec3Error),
    #[error(transparent)]
    Matrix(#[from] Mat4Error),
    #[error(transparent)]
    Quaternion(#[from] QuatError),
}
