use thiserror::Error;

#[derive(Error, Debug, Clone, Copy)]
pub enum ApplicationError {
    #[error("Target handle create failed")]
    TargetHandleCreate,
    #[error("Orschestrator create failed")]
    OrchestratorCreate,
    #[error("Window event plugin required")]
    WindowEventPluginRequired,
}
