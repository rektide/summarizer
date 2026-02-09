# Summarizer Design Document (v2)

## Overview

A Rust CLI tool that generates INDEX.md summary files for directory trees using ACP (Agent Client Protocol) to communicate with OpenCode and other compatible AI agents.

## Architecture

### Core Components

1. **CLI Entry Point** (`src/main.rs`)
   - Clap-based argument parsing
   - Orchestrates the summarization workflow
   - Handles output configuration (INDEX_MD, FRONTMATTER)

2. **ACP Client Layer** (`src/acp/`)
   - Spawns and manages `opencode acp` subprocess
   - Implements `acp::Client` trait for agent callbacks
   - `AgentProcess` for subprocess lifecycle (spawn/shutdown)
   - `SessionManager` for filepath → session_id mapping

3. **Provider System** (`src/provider/`)
   - Pluggable architecture for different summarization backends
   - Provider trait with predicate-based file matching
   - `AcpMarkdownProvider` using ACP communication
   - Requirements system for declarative capabilities

4. **Tree Walker** (`src/walk/`)
   - Performs breadth-first walk of directory tree
   - Collects file metadata and structure
   - Identifies files requiring summarization
   - `resummarize.rs` for second pass with context

5. **Output System** (`src/output/`)
   - INDEX.md markdown generation
   - Frontmatter format for YAML metadata
   - Template-based formatting

### ACP Protocol Architecture

```
summarizer (Client)
    ↓ JSON-RPC 2.0 over stdio
opencode acp (Agent)
```

The summarizer implements the `acp::Client` trait:

- `request_permission`: Auto-approve agent requests
- `session_notification`: Accumulate streaming response chunks
- Optional methods return `Error::method_not_found()`

### Provider Trait (Rust)

```rust
pub trait Provider {
    type Output;

    fn exec(&self, filepath: &Path) -> impl Future<Output = Result<Self::Output>>;
    fn predicate(&self, filepath: &Path, req: &ProviderRequirements) -> bool;
    fn requirements(&self) -> ProviderRequirementFlags;
}

pub type TextProvider = dyn Provider<Output = String>;
```

### AcpMarkdownProvider Implementation

```rust
pub struct AcpMarkdownProvider {
    conn: Arc<ClientSideConnection<SummarizerClient>>,
    file_pattern: Regex,
}

impl Provider for AcpMarkdownProvider {
    type Output = String;

    async fn exec(&self, filepath: &Path) -> Result<String> {
        let session = self.session_manager.get_or_create(filepath).await?;
        let prompt = format!("Summarize the file at {}...", filepath.display());

        self.conn.prompt(PromptRequest {
            session_id: session.id,
            prompt: vec![prompt.into()],
            meta: None,
        }).await?;

        self.client.take_response()
    }

    fn predicate(&self, filepath: &Path, _req: &ProviderRequirements) -> bool {
        self.file_pattern.is_match(filepath.to_str().unwrap_or(""))
    }
}
```

### Summary Dimensions

Configurable aspects for all summaries (same as original):

- `stack`, `feature`, `structure`, `surface`, `example`, `alts`, `improvements`, `q`, `decision`

## Workflow

1. **Agent Process Launch**
   - Spawn `opencode acp` subprocess with stdin/stdout pipes
   - Initialize ACP connection with client capabilities
   - Keep process alive for duration of summarization

2. **Discovery Phase**
   - Walk directory tree breadth-first from root to leaves
   - Collect file metadata using `walkdir`
   - Match files to providers via predicates

3. **Initial Summarization**
   - For each file, get or create ACP session via SessionManager
   - Execute provider (sends prompt via ACP)
   - Collect response from `session_notification` callbacks
   - Generate INDEX.md files at each directory level

4. **Re-summarization Phase**
   - Walk tree again with context from INDEX.md files
   - Inject parent/sibling summaries into prompts
   - Generate enhanced summaries with broader context
   - Update INDEX.md files
   - Use version tracking in INDEX.md frontmatter

5. **Agent Shutdown**
   - Gracefully drop ACP connection
   - Kill subprocess if needed

## Output Formats

1. **INDEX_MD**: Standalone markdown summary file per directory
   - Contains directory frontmatter (description)
   - Lists all files/directories with summaries
   - Includes version metadata

2. **FRONTMATTER**: Brief directory description with element summaries as content
   - YAML frontmatter with metadata
   - Concise content section

## Configuration

### CLI Options (clap derive)

- `--output`: Output format(s) [INDEX_MD | FRONTMATTER]
- `--pattern`: File pattern for matching (regex)
- `--provider`: Specific provider to use
- `--dimensions`: Enabled summary dimensions
- `--context`: Include tree context in initial pass
- `--agent`: Agent command (default: "opencode acp")

### Provider Registration

- Compile-time registration via module system
- Configuration-based selection via CLI/config file
- Priority ordering for overlapping predicates

## Implementation Phases

### Phase 0: Spike (timeboxed: 1 session)

- [ ] Minimal ACP integration - spawn opencode acp, send prompt, get response
- [ ] Document learnings, blockers, surprises
- [ ] Output: Go/no-go decision, updated design

### Phase 1: Core Infrastructure

- [ ] Implement minimal `acp::Client` trait (SummarizerClient)
- [ ] `AgentProcess` for subprocess management
- [ ] `SessionManager` with filepath mapping
- [ ] Response collection via channels
- [ ] Error handling and recovery

### Phase 2: Provider System

- [ ] Provider trait definition
- [ ] `AcpMarkdownProvider` implementation
- [ ] File predicates and requirements
- [ ] Summary dimensions configuration

### Phase 3: Tree Walker

- [ ] Breadth-first traversal with `walkdir`
- [ ] File discovery and filtering
- [ ] Provider matching
- [ ] Parallel summarization (tokio spawn)

### Phase 4: Output Formats

- [ ] INDEX.md generation
- [ ] Frontmatter format with YAML
- [ ] Version metadata in frontmatter
- [ ] Custom templates (optional)

### Phase 5: Re-summarization

- [ ] Context collection from INDEX.md files
- [ ] Second-pass orchestration
- [ ] Context injection into prompts
- [ ] Version increment tracking

### Phase 6: CLI and Config

- [ ] Clap argument parsing
- [ ] Config file support (c12/xdg-basedir)
- [ ] Progress indicators
- [ ] Error messages and UX polish

## Directory Structure (Option 2: Domain-Grouped)

```
summarizer/
├── Cargo.toml
├── src/
│   ├── main.rs                 # CLI entry, arg parsing
│   ├── lib.rs                  # Re-exports
│   ├── acp/
│   │   ├── mod.rs
│   │   ├── client.rs           # SummarizerClient impl
│   │   ├── process.rs          # AgentProcess lifecycle
│   │   └── session.rs          # SessionManager
│   ├── provider/
│   │   ├── mod.rs
│   │   ├── traits.rs           # Provider trait
│   │   ├── markdown.rs         # AcpMarkdownProvider
│   │   ├── directory.rs        # AcpDirectoryProvider
│   │   └── util.rs             # regex_predicate, etc.
│   ├── walk/
│   │   ├── mod.rs
│   │   ├── tree.rs             # Breadth-first walker
│   │   └── resummarize.rs      # Context-aware second pass
│   ├── output/
│   │   ├── mod.rs
│   │   ├── index_md.rs         # INDEX.md formatter
│   │   └── frontmatter.rs      # YAML frontmatter
│   └── config.rs               # SummaryDimensions, options
├── examples/
│   └── single_file.rs          # Summarize one file
├── tests/
│   └── integration.rs
└── README.md
```

## Dependencies

```toml
[dependencies]
agent-client-protocol = "0.9"
tokio = { version = "1", features = ["full", "process"] }
tokio-util = { version = "0.7", features = ["compat"] }
async-trait = "0.1"
anyhow = "1"
regex = "1"
walkdir = "2"
clap = { version = "4", features = ["derive"] }
c12 = "0.6"                      # Config
xdg-basedir = "1"                # Config directory
figment2 = "0.1"                 # Alternative config
```

## Success Criteria

- Successfully spawns and manages `opencode acp` subprocess
- ACP communication works reliably (initializes, prompts, receives responses)
- Providers are pluggable and testable
- Breadth-first tree traversal works correctly
- Re-summarization provides meaningful context improvements
- Output is valid, well-formatted markdown
- CLI is intuitive with good error messages

## Key Design Decisions

| Decision            | Options                      | Rationale                                                          |
| ------------------- | ---------------------------- | ------------------------------------------------------------------ |
| Language            | TypeScript vs Rust           | Rust - better subprocess control, official ACP SDK                 |
| Protocol            | ACP vs HTTP                  | ACP - generic, works with any ACP agent, official SDK              |
| Agent lifecycle     | Spawn per-file vs long-lived | Long-lived - spawn once, reuse connection                          |
| Session strategy    | One per file vs pooled       | One per file with SessionManager, pool later if needed             |
| Response collection | Channel vs shared buffer     | Channel (`tokio::sync::mpsc`) for async streaming                  |
| File structure      | Options 1-4                  | Option 2 (Domain-Grouped) - good organization without overhead     |
| Tickets             | Vertical/horizontal/spike    | Spike-first with vertical slices - reduces risk, demoable progress |

## Future Enhancements

- Detect running ACP agent instead of spawning
- Session pooling for better performance
- Configurable timeout handling
- Caching layer for unchanged files
- Watch mode for development
- Custom provider registration from plugins

# Appendix: Changes from v1 (Kimi) to v2 (Opus)

## 1. Language: TypeScript → Rust

**Change**: Complete shift from TypeScript to Rust implementation.

**Significance**:

- **Subprocess control**: Rust's `tokio::process` provides robust async subprocess management with stdin/stdout pipe handling, which is critical for communicating with `opencode acp` over stdio. TypeScript's `child_process` is adequate but Rust's ownership model prevents common concurrency bugs.
- **Type safety**: Rust's strong type system with generics and traits catches bugs at compile-time that would be runtime errors in TypeScript. For a CLI tool managing external processes, this reliability is significant.
- **Performance**: Zero-cost abstractions and no garbage collector means predictable performance, important when managing potentially hundreds of concurrent summarization requests.
- **Ecosystem fit**: The official ACP SDK is Rust-first. Using TypeScript would require implementing ACP from scratch or using unofficial bindings.

**Meaningfulness**: **HIGH** - This is not just a language preference but an enabling decision. The availability of the official `agent-client-protocol` crate makes Rust the pragmatic choice, providing battle-tested ACP implementation we'd have to build ourselves in TypeScript.

---

## 2. Protocol: HTTP API → ACP (Agent Client Protocol)

**Change**: Shift from assuming HTTP API calls to using ACP JSON-RPC 2.0 over stdio.

**Significance**:

- **Generic integration**: ACP is a standardized protocol designed by Zed/JetBrains for editor-agent interoperability. Using ACP means our tool works with _any_ ACP-compatible agent, not just OpenCode. Future agents (e.g., Claude-based, local LLMs) can be swapped in without code changes.
- **Official SDK**: The `agent-client-protocol` crate provides the heavy lifting: connection management, protocol serialization, trait implementations. We implement `acp::Client` callbacks rather than HTTP request/response handling.
- **Bidirectional communication**: ACP supports streaming responses via `session_notification` callbacks, enabling real-time progress feedback. HTTP would require polling or websockets for similar functionality.
- **No network overhead**: Stdio communication eliminates network stack overhead and authentication concerns for local subprocess communication.

**Meaningfulness**: **CRITICAL** - This is the foundational architectural insight. Moving from agent-specific HTTP APIs to a generic protocol transforms the tool from an "OpenCode summarizer" to a "generic ACP summarizer." This dramatically increases the tool's longevity and flexibility.

---

## 3. Agent Process Management: Missing → Detailed Design

**Change**: v1 had no subprocess lifecycle design. v2 includes detailed `AgentProcess` with spawn/shutdown and long-lived agent strategy.

**Significance**:

- **Connection pooling**: Spawning one long-lived agent process vs. spawning per file eliminates subprocess overhead (process creation, ACP handshake, session initialization). For a 1000-file tree, this is the difference between 1000 subprocess invocations and 1.
- **Graceful shutdown**: Proper shutdown sequence (drop connection → kill process) prevents zombie processes and resource leaks.
- **Error recovery**: Detecting subprocess crashes and implementing reconnection logic makes the tool robust to agent failures.
- **Resource management**: Long-lived process allows session reuse and potential context sharing across files.

**Meaningfulness**: **HIGH** - This is the difference between a toy prototype and a production tool. Without proper process lifecycle management, the tool would suffer from performance issues, resource leaks, and poor reliability. The long-lived strategy is a key performance optimization.

---

## 4. Session Management: Simple Format → Sophisticated Mapping

**Change**: v1 assumed we could set session IDs (`summary[project]-[...paths]-[...]-[version]`). v2 recognizes ACP generates session IDs, so we maintain internal `filepath → session_id` mapping.

**Significance**:

- **Protocol constraints**: ACP's `NewSessionRequest` doesn't accept a client-provided session ID—the agent generates it. Our design must accommodate this constraint rather than fighting it.
- **Re-summarization support**: For the second pass to reuse sessions and provide continuity, we need to track which session corresponds to which file. The mapping enables this.
- **Persistence**: Session IDs stored in INDEX.md frontmatter allow resuming work across different invocations of the tool.
- **Extensibility**: If we later implement session pooling or reuse, the mapping abstraction makes this easier.

**Meaningfulness**: **MEDIUM-HIGH** - This is a protocol-driven design adjustment. While not revolutionary, it reflects a deeper understanding of ACP constraints and provides the infrastructure for re-summarization and session reuse.

---

## 5. Provider Architecture: TypeScript Interface → Rust Trait

**Change**: v1 defined a TypeScript Provider interface. v2 defines a Rust Provider trait with `async_trait` and Zalgo enum for sync/async flexibility.

**Significance**:

- **Type system**: Rust traits with generic associated types (`type Output`) provide compile-time polymorphism without the overhead of TypeScript's runtime types.
- **Async ecosystem**: Using `async-trait` and `tokio` gives us ergonomic async/await with proper error handling. The Zalgo enum (`Ready<T>` | `Pending<Future>`) mirrors the TypeScript design but with compile-time guarantees.
- **Zero-cost abstractions**: Trait objects (`dyn Provider`) allow dynamic dispatch while maintaining Rust's performance characteristics.
- **Implementation flexibility**: Different providers can be sync or async; the trait accommodates both through the Zalgo enum.

**Meaningfulness**: **MEDIUM** - This is largely an idiomatic translation from TypeScript to Rust. The design is fundamentally the same, but the Rust implementation provides stronger type safety and better performance characteristics.

---

## 6. File Structure: Simple → Domain-Grouped with Analysis

**Change**: v1 had a basic flat structure. v2 provides 4 options with detailed analysis and recommends Option 2 (Domain-Grouped).

**Significance**:

- **Scalability**: As the project grows, grouping by domain (`acp/`, `provider/`, `walk/`, `output/`) prevents any single file from becoming unwieldy.
- **Testability**: Clear module boundaries enable unit testing of individual components (e.g., testing `acp/client.rs` without walking the filesystem).
- **Parallel development**: Developers can work on different domains independently (one on provider system, one on output formatting).
- **Reusability**: Domain grouping makes it easier to extract reusable components (e.g., `summarizer-acp` crate) if needed later.

**Meaningfulness**: **MEDIUM** - This is a project organization improvement. While not functionally significant in the short term, it reduces technical debt and makes long-term maintenance easier. The analysis demonstrates thoughtful consideration of tradeoffs.

---

## 7. Ticket Strategy: Linear → Spike-First with Vertical Slices

**Change**: v1 had linear phases (1-5). v2 has a Phase 0 spike followed by vertical-slice tickets.

**Significance**:

- **Risk reduction**: The spike (timeboxed to 1 session) validates ACP integration before we commit to full implementation. If there are blockers with `opencode acp`, we discover them early.
- **Demoable progress**: Vertical slices (single-file → tree-walk → output) provide working software at each milestone, enabling early feedback and course correction.
- **Learning iteration**: The spike's learnings inform the subsequent ticket breakdown, making estimates more accurate and design decisions evidence-based.
- **Momentum**: Getting to a working demo quickly (after ticket 2) provides visible progress and validates the approach.

**Meaningfulness**: **HIGH** - This is a strategic process improvement. Spike-first methodology is particularly valuable when integrating new technologies (ACP, OpenCode subprocess communication) where unknowns are high. It prevents over-engineering based on assumptions that may be wrong.

---

## 8. Implementation Details: Missing → Specific Patterns

**Change**: v2 adds specific implementation patterns that v1 lacked.

| v1 (Missing)        | v2 (Added)                                    | Significance                                                                                       |
| ------------------- | --------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| Response collection | Channel-based (`tokio::sync::mpsc`)           | Async streaming from ACP requires coordination; channels are the idiomatic Rust pattern            |
| Error handling      | `anyhow` for error types, detailed recovery   | Rust's error system is powerful; `anyhow` provides ergonomic error handling without losing context |
| Parallelism         | Tokio spawn for concurrent file summarization | Rust's async runtime enables true parallelism without thread management complexity                 |
| File matching       | Regex predicates in provider trait            | Consistent with TypeScript design but with compile-time regex validation                           |
| Config              | `c12` and `xdg-basedir` support               | Following AGENTS.md preferences, provides flexible configuration                                   |

**Meaningfulness**: **MEDIUM** - These are implementation details that make the tool production-ready. They reflect deep experience with Rust's async ecosystem and best practices for CLI tools.

---

## 9. Output Format: Same → Versioned Frontmatter

**Change**: v1 mentioned INDEX.md and frontmatter. v2 adds version metadata to frontmatter for re-summarization tracking.

**Significance**:

- **Re-summarization support**: Version tracking allows the tool to detect stale summaries and decide when to re-summarize.
- **Change detection**: Comparing versions across runs enables incremental updates rather than full regeneration.
- **Session linkage**: Storing session IDs in frontmatter enables session reuse across invocations.
- **Auditing**: Version history in metadata provides traceability of when and how summaries were generated.

**Meaningfulness**: **MEDIUM** - This is a design enhancement that supports the re-summarization workflow. Without version tracking, the second pass would have to regenerate all summaries, losing efficiency.

---

## 10. Discussion Questions and Decision Points

**Change**: v2 adds explicit discussion questions and decision points table.

**Significance**:

- **Explicit tradeoffs**: Documenting decisions (e.g., language, protocol, agent lifecycle) captures the reasoning for future reference.
- **Open questions**: Questions like "Can we resume/reuse sessions?" highlight areas requiring research or experimentation.
- **Collaboration**: Clear decision points enable team discussions and consensus-building.
- **Maintenance**: Future developers can understand _why_ design decisions were made, reducing "why did we do this?" questions.

**Meaningfulness**: **LOW-MEDIUM** - This is a documentation practice rather than a functional change. However, it significantly improves the design document's utility as a reference and communication tool.

---

## Summary of Impact

| Change Category        | Impact Level | Summary                                             |
| ---------------------- | ------------ | --------------------------------------------------- |
| Language (TS → Rust)   | HIGH         | Enables official ACP SDK, better subprocess control |
| Protocol (HTTP → ACP)  | CRITICAL     | Foundational shift to generic agent integration     |
| Process Management     | HIGH         | Performance and reliability of subprocess lifecycle |
| Session Mapping        | MEDIUM-HIGH  | Enables re-summarization and session reuse          |
| Provider Trait         | MEDIUM       | Idiomatic Rust implementation, type safety          |
| File Structure         | MEDIUM       | Scalability and maintainability                     |
| Spike-First            | HIGH         | Risk reduction and faster demo feedback             |
| Implementation Details | MEDIUM       | Production-ready patterns and error handling        |
| Versioned Frontmatter  | MEDIUM       | Re-summarization workflow support                   |
| Decision Documentation | LOW-MEDIUM   | Communication and maintenance value                 |

**Overall Assessment**: v2 represents a **substantially mature and production-ready design** compared to v1's conceptual sketch. The shift to ACP is the critical breakthrough—transforming the tool from an OpenCode-specific utility into a generic agent integration platform. The Rust implementation, detailed subprocess management, and spike-first methodology demonstrate a pragmatic approach to building reliable software while managing technical risk.

**Key Takeaway**: v1 was a high-level architecture sketch. v2 is a concrete implementation plan informed by deep exploration of ACP, Rust's async ecosystem, and production software engineering practices. The changes are not just different ways to do the same thing—they represent a fundamentally more robust and flexible approach.
