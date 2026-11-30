use thiserror::Error;

#[derive(Error, Debug, Clone, Copy)]
pub enum EventLoopError {
    #[error("Failed to create event loop")]
    EventLoopCreation,
    #[error("Failed to run event loop")]
    EventLoopRun,
}
