use std::pin::Pin;

use agent_client_protocol as acp;
use tokio_util::compat::{TokioAsyncReadCompatExt, TokioAsyncWriteCompatExt};

use super::client::SummarizerClient;
use super::error::{AcpError, Result};
use super::process::ProcessHandle;

/// State of the ACP connection
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Disconnected,
    Initializing,
    Connected,
    Closed,
}

/// Wrapper around ACP ClientSideConnection
pub struct AgentConnection {
    conn: Option<acp::ClientSideConnection>,
    client: SummarizerClient,
    state: ConnectionState,
}

impl AgentConnection {
    pub fn new(client: SummarizerClient) -> Self {
        Self {
            conn: None,
            client,
            state: ConnectionState::Disconnected,
        }
    }

    pub fn client(&self) -> &SummarizerClient {
        &self.client
    }

    pub fn state(&self) -> ConnectionState {
        self.state
    }

    /// Connect to an already-spawned process
    ///
    /// Returns the IO handle future that should be spawned on a LocalSet
    pub fn connect(
        &mut self,
        mut handle: ProcessHandle,
        spawner: impl Fn(Pin<Box<dyn std::future::Future<Output = ()>>>) + Send + Sync + 'static,
    ) -> Result<()> {
        let stdin = handle
            .child
            .stdin
            .take()
            .ok_or_else(|| AcpError::ConnectionError("stdin not available".into()))?;
        let stdout = handle
            .child
            .stdout
            .take()
            .ok_or_else(|| AcpError::ConnectionError("stdout not available".into()))?;

        let (conn, handle_io) = acp::ClientSideConnection::new(
            self.client.clone(),
            stdin.compat_write(),
            stdout.compat(),
            spawner,
        );

        self.conn = Some(conn);
        self.state = ConnectionState::Initializing;

        tokio::task::spawn_local(handle_io);
        Ok(())
    }

    /// Initialize the ACP connection
    pub async fn initialize(&self) -> Result<()> {
        use acp::Agent;

        let conn = self
            .conn
            .as_ref()
            .ok_or_else(|| AcpError::ConnectionError("not connected".into()))?;

        conn.initialize(acp::InitializeRequest::new(acp::ProtocolVersion::V1))
            .await?;

        Ok(())
    }

    /// Get the underlying ACP connection
    pub fn as_conn(&self) -> Result<&acp::ClientSideConnection> {
        self.conn
            .as_ref()
            .ok_or_else(|| AcpError::ConnectionError("not connected".into()))
    }
}
