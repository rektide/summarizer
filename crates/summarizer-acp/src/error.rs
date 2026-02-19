/// Main error type for ACP operations
#[derive(Debug, thiserror::Error)]
pub enum AcpError {
    #[error("Agent process error: {0}")]
    ProcessError(String),

    #[error("Connection error: {0}")]
    ConnectionError(String),

    #[error("Session error: {0}")]
    SessionError(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("ACP protocol error: {0}")]
    Acp(#[from] agent_client_protocol::Error),
}

pub type Result<T> = std::result::Result<T, AcpError>;
