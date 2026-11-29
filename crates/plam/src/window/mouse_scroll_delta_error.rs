#[derive(
    thiserror::Error, Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum MouseScrollDeltaError {
    #[error("Mouse scroll delta components must be finite")]
    NonFiniteInput,
    #[error("Mouse scroll delta components exceed the permitted range")]
    OutOfRange,
    #[error("Division by zero")]
    DivisionByZero,
}
