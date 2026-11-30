use thiserror::Error;

#[derive(Error, Debug, Clone, Copy)]
pub enum WindowError {
    #[error("Failed to create window")]
    WindowCreation,
}
