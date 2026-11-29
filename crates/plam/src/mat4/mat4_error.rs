#[derive(
    thiserror::Error, Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub enum Mat4Error {
    #[error("Matrix input contains non-finite values")]
    NonFiniteInput,
    #[error("Matrix is singular and cannot be inverted")]
    SingularMatrix,
    #[error("Invalid perspective projection parameters")]
    InvalidPerspectiveParameters,
    #[error("Invalid orthographic projection parameters")]
    InvalidOrthographicParameters,
    #[error(
        "Invalid look-at parameters: eye and center coincide, or up is parallel to the view direction"
    )]
    InvalidLookAtParameters,
    #[error("Invalid quaternion")]
    InvalidQuaternion,
    #[error("Axis must be finite and non-zero")]
    InvalidAxis,
    #[error("Matrix operation produced a non-finite result")]
    InvalidResult,
    #[error("Division by zero")]
    DivisionByZero,
    #[error("Homogeneous coordinate is zero")]
    ZeroHomogeneousCoordinate,
}
