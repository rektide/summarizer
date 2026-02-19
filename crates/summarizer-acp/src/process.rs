use std::process::Stdio;

use tokio::process::Command;

use super::error::Result;

/// Configuration for spawning an agent process
#[derive(Debug, Clone)]
pub struct ProcessConfig {
    /// Command to spawn (e.g., "opencode")
    pub command: String,
    /// Arguments to pass (e.g., ["acp"])
    pub args: Vec<String>,
}

impl Default for ProcessConfig {
    fn default() -> Self {
        Self {
            command: "opencode".into(),
            args: vec!["acp".into()],
        }
    }
}

impl ProcessConfig {
    pub fn new(command: impl Into<String>, args: Vec<String>) -> Self {
        Self {
            command: command.into(),
            args,
        }
    }

    pub fn opencode_acp() -> Self {
        Self::default()
    }
}

/// Handle to a running agent subprocess
pub struct ProcessHandle {
    pub child: tokio::process::Child,
}

impl ProcessHandle {
    pub fn new(child: tokio::process::Child) -> Self {
        Self { child }
    }

    /// Kill the subprocess
    pub async fn kill(mut self) -> Result<()> {
        self.child.kill().await?;
        Ok(())
    }
}

/// Agent process manager
pub struct AgentProcess {
    config: ProcessConfig,
}

impl AgentProcess {
    pub fn new(config: ProcessConfig) -> Self {
        Self { config }
    }

    pub fn opencode_acp() -> Self {
        Self::new(ProcessConfig::opencode_acp())
    }

    /// Spawn the agent subprocess
    pub fn spawn(&self) -> Result<ProcessHandle> {
        let child = Command::new(&self.config.command)
            .args(&self.config.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .kill_on_drop(true)
            .spawn()?;

        Ok(ProcessHandle::new(child))
    }
}
