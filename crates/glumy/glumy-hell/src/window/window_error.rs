#[derive(thiserror::Error, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WindowError {
    #[error("Failed to create window")]
    WindowCreation,
}
