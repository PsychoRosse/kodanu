#[derive(thiserror::Error, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WindowHandlerError {
    #[error("Failed to get window handle")]
    RawWindowHandle,
    #[error("Failed to get display handle")]
    RawDisplayHandle,
}
