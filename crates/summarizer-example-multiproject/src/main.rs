use std::path::PathBuf;

use agent_client_protocol as acp;
use summarizer_acp::{AgentConnection, AgentProcess, SummarizerClient};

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

            Ok::<(), anyhow::Error>(())
        })
        .await?;

    println!("\n=== Done ===");
    Ok(())
}
