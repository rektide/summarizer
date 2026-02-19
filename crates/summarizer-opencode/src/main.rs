use std::path::PathBuf;

use agent_client_protocol as acp;
use summarizer_acp::{AgentConnection, AgentProcess, SummarizerClient};

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    let args = std::env::args().collect::<Vec<_>>();

    let file_path = if args.len() > 1 {
        PathBuf::from(&args[1])
    } else {
        eprintln!("Usage: summarizer <file-path>");
        eprintln!("Example: summarizer README.md");
        std::process::exit(1);
    };

    let client = SummarizerClient::new();
    let mut connection = AgentConnection::new(client.clone());

    let process = AgentProcess::opencode_acp();
    let handle = process.spawn()?;

    let local_set = tokio::task::LocalSet::new();

    local_set
        .run_until(async move {
            connection.connect(handle, |fut| {
                tokio::task::spawn_local(fut);
            })?;

            connection.initialize().await?;

            let conn = connection.as_conn()?;
            use acp::Agent;

            let cwd = std::env::current_dir()?;
            let session_response = conn
                .new_session(acp::NewSessionRequest::new(cwd))
                .await?;

            let session_id = session_response.session_id;
            println!("Session created: {}", session_id);

            let prompt = format!(
                "Summarize the file at {}. Output a brief description suitable for an INDEX.md entry.",
                file_path.display()
            );

            conn.prompt(acp::PromptRequest::new(session_id, vec![prompt.into()]))
                .await?;

            tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

            let response = client.take_response().await;
            println!("\n=== Summary ===");
            println!("{}", response);

            Ok::<(), anyhow::Error>(())
        })
        .await?;

    Ok(())
}
