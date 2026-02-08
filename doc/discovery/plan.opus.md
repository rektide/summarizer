# Summarizer Implementation Discovery

> Exploring implementation via ACP (Agent Client Protocol) as a generic integration layer

## Tech Stack Review

### Agent Client Protocol (ACP)
Standardized protocol for communication between code editors and AI coding agents. JSON-RPC 2.0 over stdio. Designed by Zed/JetBrains for editor-agent interop.

- Protocol spec: [agentclientprotocol.com](https://agentclientprotocol.com/)
- Rust crate: [`agent-client-protocol`](https://crates.io/crates/agent-client-protocol) v0.9.4
- Key abstractions: `Client` trait (we implement), `Agent` trait (agent implements)
- Communication: Subprocess with stdin/stdout, newline-delimited JSON

### OpenCode as ACP Agent
OpenCode implements ACP via `opencode acp` command. Becomes a subprocess we can spawn and communicate with over stdio. See [opencode-acp.md](/home/rektide/src/shelliped/doc/discovery/opencode-acp.md) for detailed endpoint mapping.

### Rust Ecosystem
- `agent-client-protocol` - Official ACP SDK
- `tokio` - Async runtime (required by ACP crate)
- `tokio-util` - Stream compat for stdin/stdout
- `async-trait` - For implementing `Client` trait

---

# journal - rust acp client exploration

Found the official Rust SDK at [github.com/agentclientprotocol/rust-sdk](https://github.com/agentclientprotocol/rust-sdk). The [client.rs example](https://github.com/agentclientprotocol/rust-sdk/blob/main/examples/client.rs) shows the pattern:

## Core Flow

```rust
use agent_client_protocol as acp;

// 1. Spawn agent subprocess
let mut child = tokio::process::Command::new("opencode")
    .args(["acp"])
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .kill_on_drop(true)
    .spawn()?;

// 2. Create ClientSideConnection
let (conn, handle_io) = acp::ClientSideConnection::new(
    MyClient {},           // implements acp::Client trait
    child.stdin.take().unwrap().compat_write(),
    child.stdout.take().unwrap().compat(),
    |fut| tokio::task::spawn_local(fut),
);

// 3. Initialize connection
conn.initialize(acp::InitializeRequest {
    protocol_version: acp::V1,
    client_capabilities: acp::ClientCapabilities::default(),
    client_info: Some(acp::Implementation {
        name: "summarizer".into(),
        version: "0.1.0".into(),
        title: Some("Summarizer CLI".into()),
    }),
    meta: None,
}).await?;

// 4. Create session
let session = conn.new_session(acp::NewSessionRequest {
    mcp_servers: Vec::new(),
    cwd: std::env::current_dir()?,
    meta: None,
}).await?;

// 5. Send prompts
conn.prompt(acp::PromptRequest {
    session_id: session.session_id.clone(),
    prompt: vec!["Summarize this file...".into()],
    meta: None,
}).await?;
```

## Client Trait Implementation

We must implement `acp::Client` to handle agent callbacks:

```rust
#[async_trait::async_trait(?Send)]
impl acp::Client for SummarizerClient {
    // Required: Handle permission requests from agent
    async fn request_permission(&self, args: acp::RequestPermissionRequest) 
        -> acp::Result<acp::RequestPermissionResponse>;
    
    // Required: Handle streaming session updates (agent responses)
    async fn session_notification(&self, args: acp::SessionNotification) 
        -> acp::Result<()>;
    
    // Optional: File operations, terminal access, extensions
    // Most can return Error::method_not_found() if not needed
}
```

The `session_notification` handler receives streaming chunks:
```rust
async fn session_notification(&self, args: acp::SessionNotification) -> acp::Result<()> {
    match args.update {
        acp::SessionUpdate::AgentMessageChunk(chunk) => {
            // Accumulate response text
            if let acp::ContentBlock::Text(text) = chunk.content {
                self.response_buffer.lock().push_str(&text.text);
            }
        }
        _ => {}
    }
    Ok(())
}
```

---

# journal - subprocess management design

The summarizer needs to manage `opencode acp` as a subprocess. Design considerations:

## Launch Strategy

```rust
pub struct AgentProcess {
    child: tokio::process::Child,
    conn: acp::ClientSideConnection<SummarizerClient>,
}

impl AgentProcess {
    pub async fn spawn() -> Result<Self> {
        let mut child = Command::new("opencode")
            .args(["acp"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit()) // Let errors show
            .kill_on_drop(true)
            .spawn()?;
        
        // ... setup connection
        Ok(Self { child, conn })
    }
    
    pub async fn shutdown(mut self) -> Result<()> {
        // Graceful shutdown via ACP?
        drop(self.conn);
        self.child.kill().await?;
        Ok(())
    }
}
```

## Future: Detect Existing Agent

For later implementation - detect if an ACP-compatible agent is already running:
- Check for socket/port?
- Environment variable pointing to agent?
- ACP doesn't seem to have a discovery mechanism yet

---

# journal - session naming for summarization

From [README.md](/home/rektide/src/summarizer/README.md), we want structured session IDs:

```
summary[project]-[...paths]-<[re-]>[version-number]
```

However, looking at ACP's `NewSessionRequest`, there's no explicit session ID parameter - the agent generates one. We may need to:

1. Use OpenCode's HTTP API alongside ACP for session naming (less generic)
2. Track our own mapping: `filepath -> session_id`
3. Store session metadata in INDEX.md frontmatter for re-summarization

For now, accept agent-generated IDs and maintain internal mapping:

```rust
pub struct SessionManager {
    sessions: HashMap<PathBuf, String>, // filepath -> session_id
    conn: Arc<ClientSideConnection<...>>,
}

impl SessionManager {
    pub async fn get_or_create(&mut self, path: &Path) -> Result<&str> {
        if let Some(id) = self.sessions.get(path) {
            return Ok(id);
        }
        
        let response = self.conn.new_session(NewSessionRequest {
            cwd: path.parent().unwrap().to_path_buf(),
            ..Default::default()
        }).await?;
        
        self.sessions.insert(path.to_path_buf(), response.session_id.clone());
        Ok(&self.sessions[path])
    }
}
```

---

# journal - provider architecture in rust

Mapping the TypeScript Provider interface to Rust:

```rust
/// Result type that can be sync or async (Zalgo)
pub enum Zalgo<T> {
    Ready(T),
    Pending(Pin<Box<dyn Future<Output = T>>>),
}

/// Requirements a provider might need
pub struct ProviderRequirements {
    pub dirent: Option<std::fs::DirEntry>,
}

pub trait Provider {
    type Output;
    
    /// Execute summarization for a file
    fn exec(&self, filepath: &Path) -> impl Future<Output = Result<Self::Output>>;
    
    /// Check if this provider handles the given file
    fn predicate(&self, filepath: &Path, req: &ProviderRequirements) -> bool;
    
    /// Declare what requirements this provider needs
    fn requirements(&self) -> ProviderRequirementFlags;
}

pub type TextProvider = dyn Provider<Output = String>;
```

## ACP-backed Provider

```rust
pub struct AcpMarkdownProvider {
    conn: Arc<ClientSideConnection<SummarizerClient>>,
    file_pattern: Regex,
}

impl Provider for AcpMarkdownProvider {
    type Output = String;
    
    async fn exec(&self, filepath: &Path) -> Result<String> {
        let session = self.conn.new_session(...).await?;
        
        let prompt = format!(
            "Summarize the file at {}. Output a brief description suitable for an INDEX.md entry.",
            filepath.display()
        );
        
        self.conn.prompt(PromptRequest {
            session_id: session.session_id,
            prompt: vec![prompt.into()],
            meta: None,
        }).await?;
        
        // Collect response from session_notification callbacks
        self.client.take_response()
    }
    
    fn predicate(&self, filepath: &Path, _req: &ProviderRequirements) -> bool {
        self.file_pattern.is_match(filepath.to_str().unwrap_or(""))
    }
    
    fn requirements(&self) -> ProviderRequirementFlags {
        ProviderRequirementFlags { dirent: false }
    }
}
```

---

# journal - cargo dependencies

```toml
[package]
name = "summarizer"
version = "0.1.0"
edition = "2024"

[dependencies]
agent-client-protocol = "0.9"
tokio = { version = "1", features = ["full", "process"] }
tokio-util = { version = "0.7", features = ["compat"] }
async-trait = "0.1"
anyhow = "1"
regex = "1"
walkdir = "2"           # Directory traversal
clap = { version = "4", features = ["derive"] }
```

---

# Discussion Questions

1. **ACP session persistence**: Can we resume/reuse sessions across runs, or must each summarization be a fresh session?

2. **Parallelism constraints**: How many concurrent sessions can OpenCode handle? Should we pool a single agent process or spawn multiple?

3. **Agent detection**: How to detect if a compatible ACP agent is already running? Environment variable? Socket file?

4. **Response collection**: The `session_notification` callback is async - how best to collect the full response before returning from `exec()`?

5. **Error recovery**: If the agent process dies mid-summarization, how to detect and recover?

---

# Decision Points

| Decision | Options | Recommendation |
|----------|---------|----------------|
| Language | TypeScript vs Rust | Rust - better subprocess control, official ACP SDK |
| Protocol | ACP vs HTTP | ACP - generic, works with any ACP agent |
| Agent lifecycle | Spawn per-file vs long-lived | Long-lived - spawn once, reuse |
| Session strategy | One per file vs pooled | One per file initially, pool later |
| Response collection | Channel vs shared buffer | Channel (`tokio::sync::mpsc`) |

---

# Next Steps

1. [ ] Create Rust project skeleton with dependencies
2. [ ] Implement minimal `acp::Client` trait
3. [ ] Spawn `opencode acp` subprocess and establish connection
4. [ ] Send test prompt and capture response
5. [ ] Build out Provider trait and AcpMarkdownProvider
6. [ ] Implement directory walker with breadth-first traversal

---

# Appendix A: File Structure Options

## Option 1: Flat Module Structure

Simple, good for small projects. All core logic in `src/`.

```
summarizer/
├── Cargo.toml
├── src/
│   ├── main.rs              # CLI entry, arg parsing
│   ├── lib.rs               # Re-exports
│   ├── client.rs            # acp::Client implementation
│   ├── agent.rs             # AgentProcess spawn/manage
│   ├── provider.rs          # Provider trait + implementations
│   ├── walker.rs            # Directory traversal
│   ├── output.rs            # INDEX.md / frontmatter generation
│   └── session.rs           # Session management, ID tracking
├── tests/
│   └── integration.rs
└── README.md
```

**Pros:** Simple, easy to navigate, fast compile times  
**Cons:** Gets crowded as features grow

## Option 2: Domain-Grouped Modules

Group by functional domain. Better separation of concerns.

```
summarizer/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── acp/
│   │   ├── mod.rs
│   │   ├── client.rs        # SummarizerClient impl
│   │   ├── process.rs       # AgentProcess lifecycle
│   │   └── session.rs       # Session tracking
│   ├── provider/
│   │   ├── mod.rs           # Provider trait
│   │   ├── markdown.rs      # AcpMarkdownProvider
│   │   ├── directory.rs     # AcpDirectoryProvider
│   │   └── util.rs          # regex_predicate, etc.
│   ├── walk/
│   │   ├── mod.rs
│   │   ├── tree.rs          # Breadth-first walker
│   │   └── resummarize.rs   # Context-aware second pass
│   ├── output/
│   │   ├── mod.rs
│   │   ├── index_md.rs      # INDEX.md formatter
│   │   └── frontmatter.rs   # YAML frontmatter injection
│   └── cli.rs               # Clap definitions
├── tests/
└── README.md
```

**Pros:** Clear boundaries, scales well, testable units  
**Cons:** More boilerplate, deeper imports

## Option 3: Workspace with Crates

Multi-crate workspace. Maximum modularity, reusable components.

```
summarizer/
├── Cargo.toml               # [workspace]
├── crates/
│   ├── summarizer/          # Main binary
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       └── cli.rs
│   ├── summarizer-acp/      # ACP client library
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── client.rs
│   │       ├── process.rs
│   │       └── session.rs
│   ├── summarizer-provider/ # Provider abstractions
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── traits.rs
│   │       ├── markdown.rs
│   │       └── directory.rs
│   └── summarizer-output/   # Output formatters
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs
│           ├── index_md.rs
│           └── frontmatter.rs
├── tests/                   # Integration tests
└── README.md
```

**Pros:** Reusable crates, parallel compilation, clear APIs  
**Cons:** Overhead for small project, version coordination

## Option 4: Binary + Library Split

Single crate but clear lib/bin separation. Good middle ground.

```
summarizer/
├── Cargo.toml
├── src/
│   ├── lib.rs               # Public API for library use
│   ├── bin/
│   │   └── summarizer.rs    # CLI binary entry
│   ├── acp.rs               # ACP client + process
│   ├── provider.rs          # Provider trait + impls
│   ├── walker.rs            # Tree traversal
│   ├── output.rs            # Formatters
│   └── config.rs            # SummaryDimensions, options
├── examples/
│   └── single_file.rs       # Summarize one file
├── tests/
└── README.md
```

**Pros:** Usable as library AND binary, simple structure  
**Cons:** All code in one compilation unit

## Recommendation

Start with **Option 2 (Domain-Grouped)** - provides good organization without workspace overhead. Migrate to Option 3 if we want to publish `summarizer-acp` as a standalone crate.

---

# Appendix B: Ticket Breakdown Options

## Approach 1: Vertical Slices (Feature-Complete Iterations)

Each ticket delivers end-to-end functionality for a narrowing scope.

```
epic: summarizer-mvp
├── ticket: single-file-summary
│   ├── Spawn opencode acp process
│   ├── Send prompt for one hardcoded file
│   ├── Print response to stdout
│   └── acceptance: `summarizer file.md` prints summary
│
├── ticket: directory-walk
│   ├── Walk directory, find files matching pattern
│   ├── Summarize each file
│   ├── Print all summaries
│   └── acceptance: `summarizer src/` summarizes all .md files
│
├── ticket: index-md-output
│   ├── Generate INDEX.md per directory
│   ├── Include file table with descriptions
│   └── acceptance: INDEX.md files created in each dir
│
├── ticket: resummarization-pass
│   ├── Second pass with INDEX.md context
│   ├── Inject parent/sibling summaries
│   └── acceptance: summaries reference broader context
│
└── ticket: cli-polish
    ├── Clap argument parsing
    ├── --output flag (index-md | frontmatter)
    ├── --pattern flag for file matching
    └── acceptance: full CLI as documented
```

**Pros:** Always have working software, demo-able progress  
**Cons:** May need refactoring as abstractions emerge

## Approach 2: Horizontal Layers (Infrastructure First)

Build foundational layers, then compose features.

```
epic: summarizer-foundation
├── ticket: acp-client-impl
│   ├── Implement acp::Client trait
│   ├── Handle session_notification
│   ├── Handle request_permission (auto-approve for now)
│   └── acceptance: compiles, trait satisfied
│
├── ticket: agent-process-manager
│   ├── Spawn/kill opencode acp
│   ├── Connection lifecycle
│   ├── Reconnect on failure
│   └── acceptance: process stays alive, recovers from crash
│
├── ticket: provider-trait
│   ├── Define Provider trait
│   ├── ProviderRequirements struct
│   ├── Zalgo return type (sync/async)
│   └── acceptance: trait compiles, example impl
│
└── ticket: response-collector
    ├── Channel-based response accumulation
    ├── Timeout handling
    ├── Error propagation
    └── acceptance: can collect full response from stream

epic: summarizer-features
├── ticket: markdown-provider
├── ticket: directory-provider  
├── ticket: tree-walker
├── ticket: index-md-formatter
├── ticket: frontmatter-formatter
└── ticket: cli-interface
```

**Pros:** Solid foundations, clear dependencies  
**Cons:** Longer time to first demo, risk of over-engineering

## Approach 3: Spike Then Build

Exploratory spike followed by structured implementation.

```
spike: acp-integration-poc (timeboxed: 1 session)
├── Minimal code to spawn opencode acp
├── Send one prompt, get response
├── Document learnings, blockers, surprises
└── output: Updated discovery doc, go/no-go decision

epic: summarizer-v1 (informed by spike)
├── ticket: ... (structure based on spike learnings)
```

**Pros:** Reduces unknowns early, avoids wasted design  
**Cons:** Spike code often thrown away

## Decision Points for Ticket Breakdown

| Decision | Options | Considerations |
|----------|---------|----------------|
| **Granularity** | Large tickets vs small | Small = more overhead, large = harder to track |
| **Dependencies** | Linear vs parallel | Parallel = faster, needs clear interfaces |
| **Testing strategy** | Per-ticket vs end-to-end | Per-ticket enables TDD, end-to-end catches integration |
| **Spike first?** | Yes vs jump in | ACP is new to us, spike reduces risk |
| **MVP scope** | Single file vs full tree | Single file is faster first milestone |

## Suggested Ticket Sequence

Based on spike-first with vertical slices:

```
1. spike-acp-basics
   - Spawn opencode acp, send prompt, get response
   - Timebox: 1 session
   - Output: working prototype OR blockers identified

2. core-summarize-file  
   - Clean implementation of single-file summary
   - Provider trait with AcpMarkdownProvider
   - Deps: spike complete

3. tree-walk-summarize
   - Directory traversal (breadth-first)
   - Parallel file summarization
   - Deps: core-summarize-file

4. index-md-generation
   - Output formatter for INDEX.md
   - Directory-level summaries
   - Deps: tree-walk-summarize

5. resummarization
   - Second pass with context injection
   - Parent/sibling INDEX.md awareness
   - Deps: index-md-generation

6. cli-and-config
   - Clap CLI interface
   - Config file support (optional)
   - SummaryDimensions options
   - Deps: resummarization

7. polish-and-docs
   - Error messages, progress indicators
   - README, examples
   - Deps: cli-and-config
```

## Ticket Template

```markdown
# [ticket-id]: [title]

## Context
Why this work matters, what it unblocks.

## Acceptance Criteria
- [ ] Specific, testable outcome 1
- [ ] Specific, testable outcome 2

## Design Notes
Key decisions, relevant code patterns, links to discovery.

## Dependencies
- Blocked by: [ticket-ids]
- Blocks: [ticket-ids]

## Out of Scope
What this ticket explicitly does NOT include.
```
