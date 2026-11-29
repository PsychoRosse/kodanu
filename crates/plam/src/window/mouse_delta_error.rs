#[derive(
    thiserror::Error, Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub enum MouseDeltaError {
    #[error("Mouse delta components must be finite")]
    NonFiniteInput,
    #[error("Mouse delta components exceed the permitted range")]
    OutOfRange,
    #[error("Division by zero")]
    DivisionByZero,
}
