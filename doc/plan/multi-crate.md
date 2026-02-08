# Multi-Crate Ideas

> Individual crate concepts that could exist independently or compose together

These are standalone crate ideas - not a cohesive system, but building blocks that might prove useful.

---

## Crate: `acp-subprocess`

> Spawn and manage ACP agents as subprocesses

A thin wrapper around `agent-client-protocol` focused purely on subprocess lifecycle management. Handles spawning, health checks, reconnection, and graceful shutdown.

### Primary Structure: Process-Centric

```
acp-subprocess/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── process/
│   │   ├── mod.rs           # ProcessManager, ProcessHandle
│   │   ├── spawn.rs         # Command building, env setup
│   │   ├── health.rs        # Liveness checks, heartbeat
│   │   └── shutdown.rs      # Graceful termination
│   ├── connection/
│   │   ├── mod.rs           # ConnectionState, reconnect logic
│   │   ├── stdio.rs         # stdin/stdout stream wiring
│   │   └── retry.rs         # Backoff, max attempts
│   └── error.rs             # ProcessError, ConnectionError
└── examples/
    └── spawn_opencode.rs
```

### Alternative: Lifecycle-Centric

Group by lifecycle phase rather than component type.

```
acp-subprocess/
├── src/
│   ├── lib.rs
│   ├── startup/
│   │   ├── mod.rs
│   │   ├── command.rs       # Build Command with args/env
│   │   ├── connect.rs       # Establish ACP connection
│   │   └── initialize.rs    # Send initialize request
│   ├── runtime/
│   │   ├── mod.rs
│   │   ├── handle.rs        # AgentHandle for interaction
│   │   ├── monitor.rs       # Watch for crashes, health
│   │   └── recover.rs       # Restart on failure
│   ├── shutdown/
│   │   ├── mod.rs
│   │   ├── graceful.rs      # Clean disconnect
│   │   └── force.rs         # Kill if unresponsive
│   └── error.rs
```

### Alternative: Trait-Focused

Minimal core with trait-based extension points.

```
acp-subprocess/
├── src/
│   ├── lib.rs               # Core types, traits
│   ├── traits/
│   │   ├── mod.rs
│   │   ├── spawner.rs       # trait Spawner { spawn() }
│   │   ├── monitor.rs       # trait HealthMonitor { check() }
│   │   └── recoverer.rs     # trait Recoverer { recover() }
│   ├── default/
│   │   ├── mod.rs           # Default implementations
│   │   ├── tokio_spawner.rs
│   │   └── simple_monitor.rs
│   └── agent.rs             # AgentProcess using traits
```

---

## Crate: `acp-client-util`

> Utilities for implementing `acp::Client` trait

Provides common patterns: auto-approve permissions, response collectors, notification routers.

### Primary Structure: Utility-Grouped

```
acp-client-util/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── permission/
│   │   ├── mod.rs
│   │   ├── auto_approve.rs  # Always approve, optionally log
│   │   ├── policy.rs        # Rule-based approval
│   │   └── interactive.rs   # Prompt user (optional feature)
│   ├── response/
│   │   ├── mod.rs
│   │   ├── collector.rs     # Accumulate chunks into String
│   │   ├── streaming.rs     # Stream<Item=ContentBlock>
│   │   └── timeout.rs       # Timeout wrapper
│   ├── notification/
│   │   ├── mod.rs
│   │   ├── router.rs        # Route by session_id
│   │   └── filter.rs        # Filter notification types
│   └── client/
│       ├── mod.rs
│       ├── noop.rs          # NoopClient - rejects everything
│       └── composite.rs     # Combine multiple handlers
```

### Alternative: Pattern-Centric

Organize by design pattern being implemented.

```
acp-client-util/
├── src/
│   ├── lib.rs
│   ├── builders/            # Builder patterns
│   │   ├── mod.rs
│   │   ├── client_builder.rs
│   │   └── policy_builder.rs
│   ├── adapters/            # Adapt between interfaces
│   │   ├── mod.rs
│   │   ├── stream_adapter.rs
│   │   └── callback_adapter.rs
│   ├── composites/          # Combine behaviors
│   │   ├── mod.rs
│   │   ├── multi_handler.rs
│   │   └── fallback_chain.rs
│   └── strategies/          # Pluggable strategies
│       ├── mod.rs
│       ├── permission_strategy.rs
│       └── collection_strategy.rs
```

---

## Crate: `index-md`

> Parse and generate INDEX.md files

Focused purely on the INDEX.md format - parsing existing files, generating new ones, merging updates.

### Primary Structure: Operation-Grouped

```
index-md/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── model/
│   │   ├── mod.rs
│   │   ├── index.rs         # IndexFile struct
│   │   ├── entry.rs         # FileEntry, DirEntry
│   │   └── frontmatter.rs   # Frontmatter fields
│   ├── parse/
│   │   ├── mod.rs
│   │   ├── markdown.rs      # Parse markdown body
│   │   ├── yaml.rs          # Parse YAML frontmatter
│   │   └── table.rs         # Parse file tables
│   ├── generate/
│   │   ├── mod.rs
│   │   ├── renderer.rs      # Render to markdown
│   │   ├── table.rs         # Generate file tables
│   │   └── template.rs      # Customizable templates
│   ├── merge/
│   │   ├── mod.rs
│   │   ├── diff.rs          # Detect changes
│   │   └── update.rs        # Merge new entries
│   └── io.rs                # Read/write files
```

### Alternative: Layer-Centric

Organize by abstraction layer (low to high).

```
index-md/
├── src/
│   ├── lib.rs
│   ├── syntax/              # Low-level parsing
│   │   ├── mod.rs
│   │   ├── lexer.rs
│   │   ├── tokens.rs
│   │   └── frontmatter.rs
│   ├── ast/                 # Abstract syntax tree
│   │   ├── mod.rs
│   │   ├── nodes.rs
│   │   └── visitor.rs
│   ├── semantic/            # Semantic model
│   │   ├── mod.rs
│   │   ├── index.rs
│   │   └── entry.rs
│   ├── codegen/             # Generation
│   │   ├── mod.rs
│   │   ├── emitter.rs
│   │   └── format.rs
│   └── api.rs               # High-level API
```

### Alternative: Use-Case Centric

```
index-md/
├── src/
│   ├── lib.rs
│   ├── read/                # Reading existing INDEX.md
│   │   ├── mod.rs
│   │   ├── parser.rs
│   │   └── extractor.rs
│   ├── write/               # Creating new INDEX.md
│   │   ├── mod.rs
│   │   ├── builder.rs
│   │   └── formatter.rs
│   ├── update/              # Updating existing INDEX.md
│   │   ├── mod.rs
│   │   ├── merger.rs
│   │   └── differ.rs
│   └── types.rs             # Shared types
```

---

## Crate: `tree-summarizer`

> Walk directory trees and apply summarizers

Generic tree-walking with pluggable summarization. Not tied to ACP - could use any summarization backend.

### Primary Structure: Component-Grouped

```
tree-summarizer/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── walk/
│   │   ├── mod.rs
│   │   ├── breadth_first.rs # Bottom-up traversal
│   │   ├── depth_first.rs   # Top-down traversal
│   │   ├── filter.rs        # Include/exclude patterns
│   │   └── parallel.rs      # Concurrent walking
│   ├── summarize/
│   │   ├── mod.rs
│   │   ├── traits.rs        # Summarizer trait
│   │   ├── file.rs          # FileSummarizer
│   │   ├── directory.rs     # DirectorySummarizer
│   │   └── context.rs       # SummarizationContext
│   ├── output/
│   │   ├── mod.rs
│   │   ├── writer.rs        # trait OutputWriter
│   │   ├── index_md.rs      # INDEX.md writer
│   │   └── frontmatter.rs   # Frontmatter injector
│   ├── orchestrate/
│   │   ├── mod.rs
│   │   ├── single_pass.rs   # One traversal
│   │   └── multi_pass.rs    # Summarize then re-summarize
│   └── config.rs            # SummaryDimensions, options
```

### Alternative: Pipeline-Centric

Model as a data pipeline with stages.

```
tree-summarizer/
├── src/
│   ├── lib.rs
│   ├── pipeline/
│   │   ├── mod.rs
│   │   ├── builder.rs       # Pipeline::new().walk().summarize().output()
│   │   └── runner.rs        # Execute pipeline
│   ├── stages/
│   │   ├── mod.rs
│   │   ├── discover.rs      # Stage: find files
│   │   ├── filter.rs        # Stage: filter by pattern
│   │   ├── summarize.rs     # Stage: generate summaries
│   │   ├── contextualize.rs # Stage: add tree context
│   │   └── emit.rs          # Stage: write output
│   ├── traits.rs            # Stage trait, Item types
│   └── config.rs
```

### Alternative: Actor-Model

Each component as an independent actor/task.

```
tree-summarizer/
├── src/
│   ├── lib.rs
│   ├── actors/
│   │   ├── mod.rs
│   │   ├── walker.rs        # Sends file paths
│   │   ├── summarizer.rs    # Receives paths, sends summaries
│   │   ├── aggregator.rs    # Collects per-directory
│   │   └── writer.rs        # Writes output files
│   ├── messages/
│   │   ├── mod.rs
│   │   ├── file_found.rs
│   │   ├── summary_ready.rs
│   │   └── write_request.rs
│   ├── coordinator.rs       # Orchestrates actors
│   └── config.rs
```

---

## Crate: `frontmatter-inject`

> Inject/update YAML frontmatter in markdown files

Focused utility for frontmatter manipulation without touching document body.

### Primary Structure: Operation-Grouped

```
frontmatter-inject/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── parse/
│   │   ├── mod.rs
│   │   ├── detect.rs        # Find frontmatter boundaries
│   │   ├── extract.rs       # Pull out YAML
│   │   └── yaml.rs          # Parse YAML to Value
│   ├── transform/
│   │   ├── mod.rs
│   │   ├── merge.rs         # Merge new fields
│   │   ├── replace.rs       # Replace entirely
│   │   └── remove.rs        # Strip frontmatter
│   ├── render/
│   │   ├── mod.rs
│   │   ├── format.rs        # Format YAML
│   │   └── insert.rs        # Insert into document
│   └── io.rs                # Read/write files atomically
```

### Alternative: Minimal Flat

Small crate, flat structure is fine.

```
frontmatter-inject/
├── src/
│   ├── lib.rs               # Public API
│   ├── frontmatter.rs       # Frontmatter struct
│   ├── parser.rs            # Extract from markdown
│   ├── merger.rs            # Merge values
│   ├── renderer.rs          # Render back to string
│   └── error.rs
```

---

## Crate: `summary-dimensions`

> Configuration types for what aspects to include in summaries

Shared types defining summary dimensions (stack, features, structure, etc.).

### Primary Structure: Type-Focused

```
summary-dimensions/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── dimensions/
│   │   ├── mod.rs
│   │   ├── dimension.rs     # enum Dimension { Stack, Feature, ... }
│   │   ├── set.rs           # DimensionSet - which are enabled
│   │   └── weight.rs        # Priority/emphasis per dimension
│   ├── prompt/
│   │   ├── mod.rs
│   │   ├── template.rs      # Generate prompts from dimensions
│   │   └── builder.rs       # PromptBuilder
│   ├── config/
│   │   ├── mod.rs
│   │   ├── parse.rs         # Parse from CLI args / config file
│   │   └── defaults.rs      # Default dimension sets
│   └── serde.rs             # Serialize/deserialize
```

### Alternative: Single-File

Tiny crate, one file suffices.

```
summary-dimensions/
├── src/
│   └── lib.rs               # Everything in one file
│       # - Dimension enum
│       # - DimensionSet
│       # - DimensionConfig
│       # - prompt_for_dimensions()
```

---

## Crate: `acp-session-pool`

> Pool and reuse ACP sessions across requests

Session management layer - create sessions on demand, reuse idle ones, limit concurrency.

### Primary Structure: Pool-Centric

```
acp-session-pool/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── pool/
│   │   ├── mod.rs
│   │   ├── manager.rs       # SessionPool - acquire/release
│   │   ├── config.rs        # Max size, idle timeout
│   │   └── metrics.rs       # Pool stats
│   ├── session/
│   │   ├── mod.rs
│   │   ├── handle.rs        # PooledSession - RAII guard
│   │   ├── state.rs         # SessionState enum
│   │   └── reaper.rs        # Clean up idle sessions
│   ├── strategy/
│   │   ├── mod.rs
│   │   ├── fifo.rs          # First available
│   │   ├── affinity.rs      # Prefer same session for same dir
│   │   └── round_robin.rs
│   └── error.rs
```

### Alternative: Simple Flat

If pooling is simple, flat works.

```
acp-session-pool/
├── src/
│   ├── lib.rs
│   ├── pool.rs              # SessionPool
│   ├── session.rs           # PooledSession handle
│   ├── config.rs            # PoolConfig
│   └── error.rs
```

---

## Summary: Crate Relationships

These crates could compose in various ways:

```
┌─────────────────────────────────────────────────────────────┐
│                        summarizer (binary)                   │
├─────────────────────────────────────────────────────────────┤
│  tree-summarizer  │  summary-dimensions  │  index-md        │
├───────────────────┼──────────────────────┼──────────────────┤
│  acp-session-pool │  frontmatter-inject  │                  │
├───────────────────┴──────────────────────┘                  │
│  acp-client-util  │  acp-subprocess                         │
├───────────────────┴─────────────────────────────────────────┤
│                  agent-client-protocol (external)            │
└─────────────────────────────────────────────────────────────┘
```

Not all crates need to exist - pick based on reuse potential and complexity boundaries.
