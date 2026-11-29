use thiserror::Error;

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppError {
    #[error("Target handle create failed")]
    TargetHandleCreate,
    #[error("Orschestrator create failed")]
    OrschestratorCreate,
}
