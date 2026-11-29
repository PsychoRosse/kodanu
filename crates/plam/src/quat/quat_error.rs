#[derive(
    thiserror::Error, Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub enum QuatError {
    #[error("Quaternion input contains a non-finite value")]
    NonFiniteInput,
    #[error("Quaternion operation produced a non-finite result")]
    InvalidResult,
    #[error("Division by zero")]
    DivisionByZero,
    #[error("Cannot normalize or invert a zero-length quaternion")]
    ZeroLength,
    #[error("Axis must be finite and non-zero")]
    InvalidAxis,
}
