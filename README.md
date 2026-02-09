# summarizer

> generating INDEX.md summary files for directory trees using ACP (Agent Client Protocol)

A CLI tool that recursively summarizes directory trees by leveraging AI agents through the standardized [Agent Client Protocol](https://agentclientprotocol.com/).

## Overview

Summarizer walks your codebase breadth-first, generating `INDEX.md` files at each directory level. It uses pluggable providers to summarize different file types, then performs a second pass (re-summarization) that injects directory context for richer, more interconnected summaries.

```bash
# Summarize current directory
summarizer .

# Summarize with specific output format
summarizer --output index-md src/

# Include specific summary dimensions
summarizer --dimensions stack,feature,example .
```

## Architecture

### Core Flow

1. **Discovery**: Breadth-first walk from root to leaves, matching files to providers
2. **Initial Summarization**: Generate summaries via ACP-compatible agents
3. **Re-summarization**: Second pass with parent/sibling context for enhanced summaries

### ACP Integration

Summarizer communicates with AI agents via the Agent Client Protocol:
- Spawns `opencode acp` (or any ACP-compatible agent) as a subprocess
- JSON-RPC 2.0 over stdio
- Supports any ACP agent (OpenCode, Zed, JetBrains, etc.)

## Configuration

### CLI Options

| Flag | Description | Default |
|------|-------------|---------|
| `--output` | Output format: `index-md` or `frontmatter` | `index-md` |
| `--pattern` | File pattern to match (regex) | `.*` |
| `--dimensions` | Comma-separated summary aspects | all enabled |
| `--provider` | Specific provider to use | auto-detect |

### Summary Dimensions

Configure which aspects appear in summaries:

| Dimension | Description |
|-----------|-------------|
| `stack` | Tech stack and systems overview |
| `feature` | Features and capabilities |
| `structure` | File structure analysis |
| `surface` | API surface documentation |
| `example` | Usage examples |
| `alts` | Alternative approaches |
| `improvements` | Suggested enhancements |
| `q` | Discussion questions |
| `decision` | Decision points |

## Output Formats

### INDEX.md (default)

Standalone markdown file per directory with file descriptions and metadata.

### Frontmatter

YAML frontmatter format for static site generators and documentation systems.

## Provider System

Providers are pluggable summarizers for different file types:

```rust
pub trait Provider {
    type Output;
    async fn exec(&self, filepath: &Path) -> Result<Self::Output>;
    fn predicate(&self, filepath: &Path, req: &ProviderRequirements) -> bool;
    fn requirements(&self) -> ProviderRequirementFlags;
}
```

### Built-in Providers

- **MarkdownProvider**: Summarizes `.md` files via ACP agent
- **DirectoryProvider**: Generates directory-level overviews

### Custom Providers

Place provider implementations in the `providers/` directory. They'll be auto-discovered at runtime.

## Development

### Prerequisites

- Rust 1.80+ (Edition 2024)
- An ACP-compatible agent (e.g., OpenCode)

### Build

```bash
cargo build --release
```

### Test

```bash
cargo test
```

## Tech Stack

- **Language**: Rust
- **Protocol**: Agent Client Protocol (ACP)
- **Async Runtime**: Tokio
- **CLI**: Clap v4 with derive macros

## License

[Add license]
