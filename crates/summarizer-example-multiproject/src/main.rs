use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;

use agent_client_protocol as acp;
use tokio::sync::Mutex;
use tokio_util::compat::{TokioAsyncReadCompatExt, TokioAsyncWriteCompatExt};

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    let args: Vec<_> = std::env::args().collect();

    let (dir1, dir2) = match args.as_slice() {
        [_, d1, d2] => (PathBuf::from(d1), PathBuf::from(d2)),
        _ => {
            eprintln!("Usage: summarizer-example-multiproject <dir1> <dir2>");
            eprintln!("Example: summarizer-example-multiproject ~/src/foo ~/src/bar");
            std::process::exit(1);
        }
    };

    for dir in [&dir1, &dir2] {
        if !dir.exists() {
            eprintln!("Error: Directory does not exist: {}", dir.display());
            std::process::exit(1);
        }
    }

    println!("Spawning opencode acp...");

    let mut child = tokio::process::Command::new("opencode")
        .args(["acp"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()?;

    let stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();

    let client = ExampleClient::new();

    let local_set = tokio::task::LocalSet::new();
    
    local_set
        .run_until(async move {
            let (conn, handle_io) = acp::ClientSideConnection::new(
                client.clone(),
                stdin.compat_write(),
                stdout.compat(),
                |fut| {
                    tokio::task::spawn_local(fut);
                },
            );

            tokio::task::spawn_local(handle_io);

            println!("Initializing connection...");
            
            use acp::Agent;
            conn.initialize(acp::InitializeRequest::new(acp::ProtocolVersion::V1))
                .await?;

            println!("Connection initialized!");

            println!("\n=== Creating session for {} ===", dir1.display());
            let session1 = conn.new_session(acp::NewSessionRequest::new(dir1.clone())).await?;
            println!("Session 1: {}", session1.session_id);

            println!("\n=== Creating session for {} ===", dir2.display());
            let session2 = conn.new_session(acp::NewSessionRequest::new(dir2.clone())).await?;
            println!("Session 2: {}", session2.session_id);

            client.clear_buffer().await;

            println!("\n=== Sending prompt to session 1 ===");
            conn.prompt(acp::PromptRequest::new(
                session1.session_id.clone(),
                vec!["Summarize the README.md file. Be concise.".into()],
            ))
            .await?;

            println!("Waiting for response...");
            tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;

            let response1 = client.take_response().await;
            println!("\n=== Summary for {} ===", dir1.display());
            println!("{}", response1);

            client.clear_buffer().await;

            println!("\n=== Sending prompt to session 2 ===");
            conn.prompt(acp::PromptRequest::new(
                session2.session_id.clone(),
                vec!["Summarize the README.md file. Be concise.".into()],
            ))
            .await?;

            println!("Waiting for response...");
            tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;

            let response2 = client.take_response().await;
            println!("\n=== Summary for {} ===", dir2.display());
            println!("{}", response2);

            drop(child);
            Ok::<(), anyhow::Error>(())
        })
        .await?;

    println!("\n=== Done ===");
    Ok(())
}

#[derive(Debug, Clone)]
struct ExampleClient {
    response_buffer: Arc<Mutex<String>>,
}

impl ExampleClient {
    fn new() -> Self {
        Self {
            response_buffer: Arc::new(Mutex::new(String::new())),
        }
    }

    async fn take_response(&self) -> String {
        let mut buffer = self.response_buffer.lock().await;
        std::mem::take(&mut *buffer)
    }

    async fn clear_buffer(&self) {
        let mut buffer = self.response_buffer.lock().await;
        buffer.clear();
    }
}

#[async_trait::async_trait(?Send)]
impl acp::Client for ExampleClient {
    async fn request_permission(
        &self,
        _args: acp::RequestPermissionRequest,
    ) -> acp::Result<acp::RequestPermissionResponse> {
        Ok(acp::RequestPermissionResponse::new(
            acp::RequestPermissionOutcome::Selected(acp::SelectedPermissionOutcome::new("once")),
        ))
    }

    async fn session_notification(&self, args: acp::SessionNotification) -> acp::Result<()> {
        match args.update {
            acp::SessionUpdate::AgentMessageChunk(acp::ContentChunk { content, .. }) => {
                let text = match content {
                    acp::ContentBlock::Text(text_content) => text_content.text,
                    acp::ContentBlock::Image(_) => "<image>".into(),
                    acp::ContentBlock::Audio(_) => "<audio>".into(),
                    acp::ContentBlock::ResourceLink(resource_link) => resource_link.uri,
                    _ => "<unknown content>".into(),
                };
                let mut buffer = self.response_buffer.lock().await;
                buffer.push_str(&text);
            }
            _ => {}
        }
        Ok(())
    }

    async fn write_text_file(
        &self,
        _args: acp::WriteTextFileRequest,
    ) -> acp::Result<acp::WriteTextFileResponse> {
        Err(acp::Error::method_not_found())
    }

    async fn read_text_file(
        &self,
        _args: acp::ReadTextFileRequest,
    ) -> acp::Result<acp::ReadTextFileResponse> {
        Err(acp::Error::method_not_found())
    }

    async fn create_terminal(
        &self,
        _args: acp::CreateTerminalRequest,
    ) -> acp::Result<acp::CreateTerminalResponse, acp::Error> {
        Err(acp::Error::method_not_found())
    }

    async fn terminal_output(
        &self,
        _args: acp::TerminalOutputRequest,
    ) -> acp::Result<acp::TerminalOutputResponse> {
        Err(acp::Error::method_not_found())
    }

    async fn release_terminal(
        &self,
        _args: acp::ReleaseTerminalRequest,
    ) -> acp::Result<acp::ReleaseTerminalResponse> {
        Err(acp::Error::method_not_found())
    }

    async fn wait_for_terminal_exit(
        &self,
        _args: acp::WaitForTerminalExitRequest,
    ) -> acp::Result<acp::WaitForTerminalExitResponse> {
        Err(acp::Error::method_not_found())
    }

    async fn kill_terminal_command(
        &self,
        _args: acp::KillTerminalCommandRequest,
    ) -> acp::Result<acp::KillTerminalCommandResponse> {
        Err(acp::Error::method_not_found())
    }

    async fn ext_method(&self, _args: acp::ExtRequest) -> acp::Result<acp::ExtResponse> {
        Err(acp::Error::method_not_found())
    }

    async fn ext_notification(&self, _args: acp::ExtNotification) -> acp::Result<()> {
        Err(acp::Error::method_not_found())
    }
}
