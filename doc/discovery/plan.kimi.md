# Summarizer Design Document

## Overview
A CLI tool that generates INDEX.md summary files for directory trees using pluggable providers.

## Architecture

### Core Components

1. **CLI Entry Point**
   - Parses command-line arguments and options
   - Orchestrates the summarization workflow
   - Handles output configuration (INDEX_MD, FRONTMATTER)

2. **Tree Walker**
   - Performs breadth-first walk up the directory tree
   - Collects file metadata and structure
   - Identifies files requiring summarization

3. **Provider System**
   - Pluggable architecture for different summarization backends
   - Provider interface with predicate-based file matching
   - Requirements system for declarative capabilities

4. **Re-summarizer**
   - Second pass that injects tree context into summaries
   - Provides hierarchical context from parent directories
   - Versioned session IDs for tracking

### Provider Interface

```typescript
interface Provider<T> {
  exec(filepath: string): T | Promise<T>
  predicate(filepath: string, options: Partial<ProviderRequirements>): boolean | Promise<boolean>
  requirements(): ProviderRequirementsOptions | Promise<ProviderRequirementsOptions>
}
```

### Provider Types

1. **OpencodeMarkdownSummary**
   - Spawns new opencode sessions per file
   - Session ID format: `summary[project]-[...paths]-<[re-]>[version-number]`
   - Supports summary context injection
   - Optional system prompt flag

2. **OpencodeDirectorySummary**
   - Specialized provider for directory-level summaries

### Summary Dimensions

Configurable aspects for all summaries:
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

1. **Discovery Phase**
   - Walk directory tree breadth-first from root to leaves
   - Collect file metadata (dirent, paths)
   - Match files to providers via predicates

2. **Initial Summarization**
   - Execute providers for matched files
   - Generate INDEX.md files at each directory level
   - Store summaries with metadata

3. **Re-summarization Phase**
   - Walk tree again with context
   - Inject parent/sibling summaries into prompts
   - Generate enhanced summaries with broader context
   - Update INDEX.md files

## Output Formats

1. **INDEX_MD**: Standalone markdown summary file per directory
2. **FRONTMATTER**: Brief directory description with element summaries as content

## Configuration

### CLI Options
- `--output`: Output format(s) [INDEX_MD | FRONTMATTER]
- `--provider`: Specific provider to use
- `--dimensions`: Enabled summary dimensions
- `--context`: Include tree context in initial pass

### Provider Registration
- Auto-discovery of providers in `providers/` directory
- Configuration-based provider selection
- Priority ordering for overlapping predicates

## Implementation Phases

### Phase 1: Core Infrastructure
- [ ] CLI argument parsing
- [ ] Tree walking implementation
- [ ] Provider interface definition
- [ ] Basic file matching predicates

### Phase 2: Provider System
- [ ] OpencodeMarkdownSummary provider
- [ ] Session management
- [ ] Context injection system
- [ ] Provider requirements API

### Phase 3: Re-summarization
- [ ] Context collection from INDEX.md files
- [ ] Second-pass orchestration
- [ ] Versioned session IDs
- [ ] Incremental updates

### Phase 4: Output Formats
- [ ] INDEX.md generation
- [ ] Frontmatter format
- [ ] Multi-format output
- [ ] Custom templates

### Phase 5: Polish
- [ ] Configuration file support
- [ ] Watch mode for development
- [ ] Caching layer
- [ ] Progress indicators

## Directory Structure

```
summarizer/
├── src/
│   ├── cli.ts                 # Entry point
│   ├── walker.ts              # Tree traversal
│   ├── providers/
│   │   ├── base.ts            # Provider interface
│   │   ├── opencode-md.ts     # OpencodeMarkdownSummary
│   │   ├── opencode-dir.ts    # OpencodeDirectorySummary
│   │   └── utils.ts           # regexPredicate, etc.
│   ├── output/
│   │   ├── index-md.ts        # INDEX.md formatter
│   │   └── frontmatter.ts     # Frontmatter formatter
│   ├── resummarizer.ts        # Re-summarization logic
│   └── types.ts               # Shared type definitions
├── providers/                 # User-defined providers
├── tests/
└── README.md
```

## Dependencies

- File system traversal
- opencode SDK (for Opencode providers)
- Markdown parsing/generation
- Configuration management

## Success Criteria

- Successfully summarizes arbitrary directory trees
- Providers are pluggable and testable
- Re-summarization provides meaningful context improvements
- Output is valid, well-formatted markdown
- CLI is intuitive with good error messages
