# Summarizer Design Document

## Overview

A CLI tool that generates INDEX.md summary files for directory trees using pluggable providers, built in Rust with the Agent Client Protocol (ACP) for generic AI agent integration.

## Tech Stack

- **Language**: Rust (Edition 2024)
- **Protocol**: Agent Client Protocol (ACP) - JSON-RPC 2.0 over stdio
- **Agent**: OpenCode via `opencode acp` subprocess
- **Async Runtime**: Tokio

### Key Dependencies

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
```

## Architecture

### Core Components

#### 1. CLI Entry Point (`src/cli.rs`)
- Clap-based argument parsing with derive macros
- Orchestrates the summarization workflow
- Output format configuration (--output index-md|frontmatter)

#### 2. ACP Integration (`src/acp/`)
- **Client** (`client.rs`): Implements `acp::Client` trait
  - `request_permission`: Auto-approve for automated use
  - `session_notification`: Collect streaming responses
- **Process** (`process.rs`): `AgentProcess` struct for lifecycle management
  - Spawn `opencode acp` subprocess with piped stdio
  - Establish `ClientSideConnection`
  - Graceful shutdown and error recovery
- **Session** (`session.rs`): Session ID tracking per file
  - Maps `PathBuf -> session_id` for re-summarization

#### 3. Provider System (`src/provider/`)
- **Trait** (`mod.rs`):
  ```rust
  pub trait Provider {
      type Output;
      async fn exec(&self, filepath: &Path) -> Result<Self::Output>;
      fn predicate(&self, filepath: &Path, req: &ProviderRequirements) -> bool;
      fn requirements(&self) -> ProviderRequirementFlags;
  }
  ```
- **Markdown Provider** (`markdown.rs`): ACP-backed file summarizer
- **Directory Provider** (`directory.rs`): Directory-level summaries
- **Utilities** (`util.rs`): Regex predicates, requirements helpers

#### 4. Tree Walker (`src/walk/`)
- **Traversal** (`tree.rs`): Breadth-first directory walk
- **Re-summarize** (`resummarize.rs`): Second pass with context injection
  - Collects parent/sibling summaries from INDEX.md files
  - Injects context into prompts for enhanced summaries

#### 5. Output Formatters (`src/output/`)
- **INDEX.md** (`index_md.rs`): Standalone markdown summary per directory
- **Frontmatter** (`frontmatter.rs`): YAML frontmatter with element summaries

### Summary Dimensions

Configurable aspects for all summaries (mirrors original design):
- `stack`: Tech stack overview
- `feature`: Feature descriptions  
- `structure`: File structure analysis
- `surface`: API surface documentation
- `example`: Usage examples
- `alts`: Alternative approaches
- `improvements`: Suggested enhancements
- `q`: Discussion questions
- `decision`: Decision points

## Workflow

### Phase 1: Discovery
1. Breadth-first walk from root to leaves
2. Match files to providers via predicates
3. Build file -> provider mapping

### Phase 2: Initial Summarization
1. Create ACP session per file (mapped for reuse)
2. Send summarization prompts
3. Collect responses via `session_notification` callbacks
4. Generate INDEX.md at each directory level

### Phase 3: Re-summarization
1. Second breadth-first walk
2. Read existing INDEX.md files for context
3. Inject parent/sibling summaries into prompts
4. Generate enhanced summaries
5. Update INDEX.md files

## Implementation Strategy: Spike Then Vertical Slices

### Spike (Timeboxed: 1 session)
**Goal**: Validate ACP integration approach
- Spawn `opencode acp` subprocess
- Send test prompt, receive response
- Document blockers and surprises
- **Output**: Go/no-go decision, updated design

### Ticket Sequence

#### 1. acp-client-impl
Implement the `acp::Client` trait:
- `request_permission`: Auto-approve all requests
- `session_notification`: Accumulate text chunks via `tokio::sync::mpsc` channel
- Response timeout handling

**Acceptance**: Can receive streamed responses from agent

#### 2. agent-process-manager
Lifecycle management for `opencode acp`:
- Spawn with piped stdin/stdout
- Create `ClientSideConnection` with `tokio_util::compat` streams
- Initialize with `InitializeRequest`
- Graceful shutdown on drop

**Acceptance**: Process starts, connects, handles multiple prompts

#### 3. provider-trait-and-markdown
Provider abstraction and first implementation:
- Define `Provider` trait with async `exec()`
- `AcpMarkdownProvider` using ACP sessions
- Regex-based file matching predicate
- Error propagation from agent failures

**Acceptance**: Can summarize a single hardcoded file

#### 4. tree-walk-summarize
Directory traversal and batch processing:
- Breadth-first walk with `walkdir`
- Parallel file summarization (respecting agent concurrency limits)
- Collect results into directory structures

**Acceptance**: `summarizer src/` summarizes all matching files

#### 5. index-md-generation
Output formatting:
- Generate INDEX.md with file table
- Directory-level descriptions
- Proper markdown formatting

**Acceptance**: INDEX.md files created in each directory

#### 6. resummarization
Context-aware second pass:
- Parse existing INDEX.md for context
- Inject parent/sibling summaries into prompts
- Update summaries with broader context

**Acceptance**: Summaries reference broader directory context

#### 7. cli-and-config
Full CLI interface:
- Clap derive-based argument parsing
- `--output` flag (index-md | frontmatter)
- `--pattern` for file matching
- `--dimensions` for enabled summary aspects

**Acceptance**: Complete CLI as documented

## Directory Structure

```
summarizer/
├── Cargo.toml
├── src/
│   ├── main.rs                 # Binary entry
│   ├── cli.rs                  # Clap argument definitions
│   ├── lib.rs                  # Library exports
│   ├── acp/
│   │   ├── mod.rs
│   │   ├── client.rs           # SummarizerClient impl
│   │   ├── process.rs          # AgentProcess lifecycle
│   │   └── session.rs          # Session tracking
│   ├── provider/
│   │   ├── mod.rs              # Provider trait
│   │   ├── markdown.rs         # AcpMarkdownProvider
│   │   ├── directory.rs        # Directory summarizer
│   │   └── util.rs             # Predicates, helpers
│   ├── walk/
│   │   ├── mod.rs
│   │   ├── tree.rs             # Breadth-first walker
│   │   └── resummarize.rs      # Context injection pass
│   └── output/
│       ├── mod.rs
│       ├── index_md.rs         # INDEX.md formatter
│       └── frontmatter.rs      # YAML frontmatter
├── tests/
│   └── integration.rs
└── README.md
```

## Decision Points

| Decision | Choice | Rationale |
|----------|--------|-----------|
| Language | Rust | Official ACP SDK, better subprocess control than TypeScript |
| Protocol | ACP over stdio | Generic - works with any ACP agent, not just OpenCode |
| Agent lifecycle | Long-lived single process | Lower overhead than spawn-per-file |
| Module structure | Domain-grouped | Clear boundaries, scales without workspace overhead |
| Implementation order | Spike → Vertical slices | Validate approach before building foundations |
| Response collection | Channel-based | `tokio::sync::mpsc` pairs well with async callbacks |

## Open Questions

1. **Session persistence**: Can we reuse ACP sessions across CLI invocations?
2. **Concurrency limits**: How many parallel sessions can OpenCode handle?
3. **Agent detection**: Should we detect existing ACP agents via environment/socket?
4. **Incremental updates**: How to skip unchanged files efficiently?

## Success Criteria

- Successfully summarizes arbitrary directory trees
- Providers are pluggable via trait system
- Re-summarization provides meaningful context improvements
- Output is valid, well-formatted markdown
- CLI is intuitive with good error messages
- Single agent process handles entire run efficiently

---

# Appendix: Changes from Original Plan

## 1. Language: TypeScript → Rust

**Original**: TypeScript with opencode SDK
**New**: Rust with `agent-client-protocol` crate

**Significance**: 
- Rust provides better subprocess control and memory safety for a CLI tool
- Official ACP SDK exists only for Rust currently
- Eliminates Node.js runtime dependency for users
- Enables systems-level optimizations (parallelism, resource management)

## 2. Protocol: HTTP API → ACP over stdio

**Original**: Direct OpenCode HTTP API calls
**New**: ACP (Agent Client Protocol) via JSON-RPC over stdio

**Significance**:
- Generic integration layer works with any ACP-compliant agent (Zed, JetBrains, future agents)
- Not locked into OpenCode-specific API
- Standardized protocol with clear lifecycle management
- Subprocess model aligns with CLI tool architecture

## 3. Agent Lifecycle: Spawn-per-file → Long-lived Process

**Original**: Spawn new opencode sessions per file
**New**: Single `opencode acp` subprocess for entire run

**Significance**:
- Dramatically reduced overhead (no process spawn per file)
- Better resource utilization
- Enables session reuse and connection pooling
- Faster execution on large trees

## 4. Architecture: Flat Modules → Domain-Grouped

**Original**: Simple flat structure (`src/cli.ts`, `src/walker.ts`, etc.)
**New**: Domain-grouped modules (`src/acp/`, `src/provider/`, `src/walk/`, `src/output/`)

**Significance**:
- Clearer boundaries between concerns
- Easier to test individual components
- Scales better as features grow
- Follows Rust community conventions
- Can migrate to workspace crates later if needed

## 5. Implementation Approach: Phased → Spike Then Vertical Slices

**Original**: 5 sequential phases (Core Infrastructure → Provider System → Re-summarization → Output Formats → Polish)
**New**: Spike (validation) followed by vertical slices (end-to-end features)

**Significance**:
- Reduces risk by validating ACP integration before building
- Each ticket delivers working functionality (demo-able progress)
- Earlier feedback on the approach
- Avoids over-engineering abstractions before understanding constraints

## 6. Response Collection: Direct Return → Channel-Based

**Original**: Implicit async return values
**New**: `tokio::sync::mpsc` channel for collecting streaming responses

**Significance**:
- Required by ACP's callback-based `session_notification` API
- Properly handles streaming text chunks from agent
- Enables timeout and cancellation handling
- More explicit control over async flow

## 7. Session IDs: Format Specification → Agent-Generated with Mapping

**Original**: Structured format `summary[project]-[...paths]-<[re-]>[version-number]`
**New**: Accept agent-generated IDs, maintain `HashMap<PathBuf, String>` mapping

**Significance**:
- ACP protocol generates session IDs internally
- Cleaner separation: protocol handles IDs, we handle mapping
- Still enables re-summarization via our own tracking
- Simpler integration with ACP crate

## 8. Added: Explicit Discussion Questions and Decision Tables

**Original**: Technical specification only
**New**: Open questions section and decision rationale tables

**Significance**:
- Documents why choices were made
- Captures remaining uncertainties for future resolution
- Makes design review easier
- Reduces tribal knowledge

## Summary

The new plan represents a shift from **application-focused** to **integration-focused** architecture. Rather than building a TypeScript app that uses OpenCode, we're building a Rust CLI that integrates with any ACP-compliant agent via a standardized protocol. This provides:

- **Better performance** (Rust + single long-lived process)
- **Better portability** (no Node.js dependency)
- **Better interoperability** (works with any ACP agent)
- **Lower risk** (spike validation before full build)
- **Clearer evolution path** (domain-grouped modules can become crates)

The core concepts (providers, dimensions, re-summarization, INDEX.md generation) remain unchanged—only the implementation technology and strategy have evolved based on discovery of the ACP ecosystem.
