use thiserror::Error;

pub type Result<T> = std::result::Result<T, KovaxError>;

#[derive(Debug, Error)]
pub enum KovaxError {
    #[error("policy denied: {0}")]
    PolicyDenied(String),

    #[error("session not found: {0}")]
    SessionNotFound(String),

    #[error("tab not found: {0}")]
    TabNotFound(String),

    #[error("element ref not found: {0}")]
    RefNotFound(String),

    #[error("navigation failed: {0}")]
    Navigation(String),

    #[error("backend error: {0}")]
    Backend(String),

    #[error("invalid argument: {0}")]
    InvalidArgument(String),

    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl KovaxError {
    pub fn to_mcp_message(&self) -> String {
        self.to_string()
    }
}
