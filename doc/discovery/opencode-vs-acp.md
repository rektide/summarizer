# OpenCode HTTP API vs ACP Protocol Feature Comparison

Comparison of `opencode_rs` (HTTP REST API) capabilities against ACP (Agent Client Protocol) equivalents.

---

## Session Management

| opencode_rs | Description | ACP Equivalent |
|-------------|-------------|----------------|
| `sessions.list()` | List sessions with filtering | `unstable_listSessions` |
| `sessions.get()` | Get session details | Session ID returned from `newSession` |
| `sessions.create()` | Create new session | `newSession` |
| `sessions.delete()` | Delete session | No direct equivalent |
| `sessions.fork()` | Fork session at message | `unstable_forkSession` |
| `sessions.abort()` | Abort active session | `cancel` |
| `sessions.status()` | Get status of all sessions | No direct equivalent |
| `sessions.children()` | Get child/forked sessions | No direct equivalent |
| `sessions.share()` / `unshare()` | Create/remove shareable link | No direct equivalent |
| `sessions.diff()` | Get file changes from message | No direct equivalent |
| `sessions.summarize()` | Generate AI summary | No direct equivalent |
| `sessions.revert()` / `unrevert()` | Revert/restore messages | No direct equivalent |
| `sessions.init()` | Initialize AGENTS.md | No direct equivalent |
| - | Resume previous session | `unstable_resumeSession` |
| - | Load existing session | `loadSession` |
| - | Change session model | `unstable_setSessionModel` |

## Messages & Prompts

| opencode_rs | Description | ACP Equivalent |
|-------------|-------------|----------------|
| `messages.list()` | Get all messages in session | No direct equivalent |
| `messages.get()` | Get specific message | No direct equivalent |
| `messages.create()` / `prompt()` | Send message/prompt | `prompt` |
| `messages.command()` | Execute slash command | `prompt` with command text |
| `messages.shell()` | Run shell command | No direct equivalent |
| `messages.prompt_async()` | Send message asynchronously | `prompt` (async by default) |
| `parts.update()` | Update message part | No direct equivalent |
| `parts.delete()` | Delete message part | No direct equivalent |
| - | Cancel in-progress prompt | `cancel` |

## Events & Streaming

| opencode_rs | Description | ACP Equivalent |
|-------------|-------------|----------------|
| `subscribe()` | Subscribe to directory events | No direct equivalent |
| `subscribe_session()` | Subscribe to session events | `session_notification` callback |
| `subscribe_global()` | Subscribe to global events | No direct equivalent |
| SSE streaming | Server-sent events stream | `session_notification` provides streaming updates |
| - | Agent message chunks | `SessionUpdate::AgentMessageChunk` |
| - | Tool call updates | `SessionUpdate::AgentMessageChunk` with tool content |
| - | Plan/todo updates | `SessionUpdate` with plan entries |
| - | Reasoning updates | `SessionUpdate` with reasoning content |

## Permissions

| opencode_rs | Description | ACP Equivalent |
|-------------|-------------|----------------|
| `permissions.list()` | List pending permission requests | No direct equivalent |
| `permissions.reply()` | Approve/deny permission | `request_permission` callback returns decision |
| - | Permission request from agent | `request_permission` callback invoked by agent |
| - | Permission options | `RequestPermissionRequest.permissionOptions` |

## Files

| opencode_rs | Description | ACP Equivalent |
|-------------|-------------|----------------|
| `files.list()` | List files in directory | No direct equivalent |
| `files.read()` | Read file content | `read_text_file` callback |
| `files.write()` | Write file content | `write_text_file` callback |
| - | Agent requests to read file | `read_text_file` callback invoked by agent |
| - | Agent requests to write file | `write_text_file` callback invoked by agent |
| - | Open file notification | No direct equivalent |
| - | Close file notification | No direct equivalent |

## Search

| opencode_rs | Description | ACP Equivalent |
|-------------|-------------|----------------|
| `find.glob()` | Glob pattern file search | No direct equivalent |
| `find.grep()` | Content search | No direct equivalent |
| `find.list()` | List directory contents | No direct equivalent |

## MCP (Model Context Protocol)

| opencode_rs | Description | ACP Equivalent |
|-------------|-------------|----------------|
| `mcp.list()` | Get MCP server status | No direct equivalent |
| `mcp.add()` | Add MCP server | `newSession` with `mcpServers` |
| `mcp.connect()` | Connect MCP server | No direct equivalent |
| `mcp.disconnect()` | Disconnect MCP server | No direct equivalent |
| `mcp.auth()` / `auth.callback()` | OAuth flow for MCP | No direct equivalent |

## PTY (Pseudo-Terminal)

| opencode_rs | Description | ACP Equivalent |
|-------------|-------------|----------------|
| `pty.list()` | List active PTY sessions | No direct equivalent |
| `pty.create()` | Create PTY session | `create_terminal` callback |
| `pty.get()` | Get PTY details | No direct equivalent |
| `pty.update()` | Update PTY properties | No direct equivalent |
| `pty.delete()` | Remove PTY session | `release_terminal` callback |
| `pty.connect()` | WebSocket for PTY I/O | `terminal_output` callback |
| - | Agent creates terminal | `create_terminal` callback invoked |
| - | Agent writes to terminal | `terminal_output` callback |
| - | Agent waits for exit | `wait_for_terminal_exit` callback |
| - | Agent kills command | `kill_terminal_command` callback |

## Configuration

| opencode_rs | Description | ACP Equivalent |
|-------------|-------------|----------------|
| `config.get()` | Get configuration | No direct equivalent |
| `config.update()` | Update configuration | No direct equivalent |
| `providers.list()` | List AI providers | No direct equivalent |

## Tools & Agents

| opencode_rs | Description | ACP Equivalent |
|-------------|-------------|----------------|
| `tools.list()` | List available tools | No direct equivalent |
| `tools.ids()` | List tool IDs | No direct equivalent |
| `misc.agents()` | List AI agents/modes | `setSessionMode` (modes exist) |

## Project & Worktree

| opencode_rs | Description | ACP Equivalent |
|-------------|-------------|----------------|
| `project.list()` | List opened projects | No direct equivalent |
| `project.current()` | Get current project | No direct equivalent |
| `project.update()` | Update project properties | No direct equivalent |
| `worktree.create()` | Create git worktree | No direct equivalent |
| `worktree.list()` | List worktrees | No direct equivalent |
| `worktree.delete()` | Remove worktree | No direct equivalent |
| `worktree.reset()` | Reset to default branch | No direct equivalent |

## Global & Health

| opencode_rs | Description | ACP Equivalent |
|-------------|-------------|----------------|
| `misc.health()` | Health check | No direct equivalent |
| `misc.dispose()` | Dispose all instances | No direct equivalent |
| `misc.events()` | Global event stream | No direct equivalent |
| `misc.command()` | List available commands | No direct equivalent |

## ACP-Only Features

| Feature | Description | opencode_rs Equivalent |
|---------|-------------|------------------------|
| `initialize` | Protocol handshake | Implicit (HTTP doesn't need) |
| `authenticate` | Authentication method | No direct equivalent (uses HTTP auth) |
| `ext_method` | Extension methods | No direct equivalent |
| `ext_notification` | Extension notifications | No direct equivalent |
| `protocol_version` | Version negotiation | No direct equivalent |
| `agent_capabilities` | Capability discovery | No direct equivalent |
| `client_capabilities` | Client capability advertisement | No direct equivalent |

---

## Summary

**ACP is agent-centric** - Protocol focused on agent-client communication via callbacks and prompts.

**opencode_rs HTTP API is server-centric** - Full CRUD over all server resources (sessions, messages, files, config, etc.).

**Key differences:**
- HTTP API has broader surface area (project management, worktrees, sharing, etc.)
- ACP has deeper agent integration (bidirectional callbacks, capability negotiation)
- ACP requires subprocess management; HTTP requires running server
- HTTP API supports multiple clients; ACP is typically 1:1 client-agent
