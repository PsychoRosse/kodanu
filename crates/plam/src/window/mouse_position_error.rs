#[derive(
    thiserror::Error, Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum MousePositionError {
    #[error("Mouse position components must be finite")]
    NonFiniteInput,
    #[error("Mouse position components exceed the permitted range")]
    OutOfRange,
}
