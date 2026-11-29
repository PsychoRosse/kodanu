use thiserror::Error;

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApplicationError {
    #[error("Target handle create failed")]
    TargetHandleCreate,
    #[error("Orschestrator create failed")]
    OrchestratorCreate,
}
