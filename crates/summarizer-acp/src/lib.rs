//! ACP (Agent Client Protocol) utilities for managing agent subprocesses
//!
//! This crate provides utilities for spawning and managing ACP-compatible
//! agent subprocesses, with helpers for implementing the `acp::Client` trait.

pub mod client;
pub mod connection;
pub mod error;
pub mod process;

pub use client::SummarizerClient;
pub use connection::{AgentConnection, ConnectionState};
pub use error::{AcpError, Result};
pub use process::{AgentProcess, ProcessConfig, ProcessHandle};
