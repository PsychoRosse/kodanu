use thiserror::Error;

#[derive(Error, Debug, Clone, Copy)]
pub enum WindowHandlerError {
    #[error("Failed to get window handle")]
    RawWindowHandle,
    #[error("Failed to get display handle")]
    RawDisplayHandle,
}
