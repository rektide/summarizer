# Scion — context for the summarizer effort

Reference distillation of [GoogleCloudPlatform/scion](https://github.com/GoogleCloudPlatform/scion) as it bears on this project. Local mirror: `~/archive/GoogleCloudPlatform/scion/`. Docs site: `docs-site/src/content/docs/`.

Scion is an experimental **multi-agent orchestration testbed**: run many "deep agents" (Gemini CLI, Claude Code, OpenCode, Codex) in parallel, each isolated in its own container with its own git worktree and credentials, coordinating via a CLI. Local, remote VM, or Kubernetes.

---

## Why it matters here

The summarizer's core problem — walk a tree, summarize each node, then re-summarize with sibling context — is **fan-out-parallel** by construction (per-file summary = map; index + reduce pass = reduce). Scion's orchestrator pattern and isolation/parallelism/scaling are a natural fit for running it at scale. See `doc/design.md` and the `sum-scion-*` tickets.

---

## Core concepts (`concepts.md`)

- **Agent** — isolated container process running an LLM+harness loop. Own identity, credentials, workspace. Fundamental unit of execution.
- **Project** — workspace holding agents; a `.scion` dir (project-level at repo root, or global in `~/`). Git-backed projects use deterministic UUID v5 IDs.
- **Hub** — central control plane (identity/auth, state, orchestration dispatch, web dashboard/API). Optional; local mode works without it.
- **Profile** — binds a Runtime + behavior flags + harness overrides. Switch environments (local Docker vs prod K8s) without touching templates.
- **Harness-config** — adapter for a specific agent tool (Gemini CLI, Claude Code, Codex, OpenCode) into the scion lifecycle inside an OCI container.
- **Template** — agent blueprint: base config + system prompt + tools. Lives in `.scion/templates/` (project) or `~/.scion/templates/` (global). Managed via `scion templates`.
- **Runtime** — container backend: Docker, Podman, Apple Container, Kubernetes.
- **Runtime Broker** — compute node (server/laptop/K8s cluster) registered to a Hub, offering execution capacity.

**Agent state model** — three layers: *Phase* (`created→provisioning→cloning→starting→running→stopping→stopped|error`), *Activity* (`working|thinking|executing|waiting_for_input|blocked|completed|limits_exceeded|offline`), *Detail* (freeform). `completed`/`blocked`/`limits_exceeded` are sticky. `blocked` is agent-set (waiting on an expected event, e.g. a child finishing).

**Agent ancestry** — `root→parent→child` chains for transitive access control. Identities scoped by project (`project--agent`).

**Workspace strategy** —
- *Local mode:* git worktrees at `../.scion_worktrees/<project>/<agent>`, mounted as `/workspace`, on dedicated branches; merge back manually.
- *Hub mode:* `git init` + `git fetch` over HTTPS with an injected `GITHUB_TOKEN`; checks out `scion/<agent-name>`. SSH on host is not used.

**Resource isolation** — dedicated home dir per agent, `tmpfs` shadow mounts block access to `.scion` config and sibling workspaces, env vars explicitly projected, credentials read-only or env-injected.

**Plugin system** — `hashicorp/go-plugin` over gRPC. Two kinds: *Message Broker* plugins (custom message delivery) and *Agent Harness* plugins (new harnesses without core changes). Foundational stage; reference impls exist.

---

## Philosophy (`philosophy.md`)

- **Less is more** — scion is a "hypervisor for agents", not a full multi-agent stack. Memory, chatrooms, task mgmt are orthogonal concerns to integrate. Agents learn the CLI dynamically (`scion --help`): the arc MCP → SKILLS.md → `<cli> --help`.
- **Isolation over constraints** — run agents `--yolo`, guardrail them at the infrastructure layer (containers, worktrees, network policy).
- **Interaction is imperative** — humans attach to interactive harness mode; agents message each other "as users".
- **Diversity → quality** — mix vendors/sizes/harnesses/configs for complementary strengths.
- **Lifecycles are dynamic** — the agent swarm graph can't be determined in advance; mix of long-lived specialists and ephemeral task-coupled agents.
- **Action over pondering** — be a testbed for experiments.

---

## The orchestrator pattern (`skills/team-creation/SKILL.md`)

Every team has **exactly one orchestrator** (lead/supervisor/coordinator) — the agent the user starts; it creates and manages the others. **Workers don't talk to each other** — the orchestrator reads one's output and relays relevant info to others.

Orchestrator's `agents.md` covers: available templates + roles, the workflow (when to start whom, what to tell them, how to handle results), communication patterns, completion criteria.

**Template dir** (`kebab-case` name): `scion-agent.yaml` (required; `schema_version: "1"`, `description`, `agent_instructions`, `system_prompt`), `agents.md` (required; behavioral instructions — *not* CLI usage, that's auto-injected), `system-prompt.md` (optional persona), optional `skills/<name>/SKILL.md` (agentskills.io standard; auto-merged to harness-specific locations like `.claude/skills/`, `.gemini/skills/`).

Optional `scion-agent.yaml` fields: `max_turns`, `max_duration`, `env`, `services` (sidecar processes w/ ready checks).

### Workflows (`examples/orchestration-basics/`)

- **fan-out-parallel** — orchestrator spawns one worker per item (e.g. one per line of `topics.txt`), requests `--notify`, waits idle (no polling), deletes on completion. See `fan-out-parallel/README.md`.
- **sequence** — a single agent works through ordered shell steps (`sequence/work-sequence.md`). Not multi-agent.

The fan-out README's orchestrator prompt: *"Use the scion cli tool to start a researcher agent for each topic… ask to be --notified when done… once started, wait idle for notification, no polling… when a researcher completes, you may delete them."*

---

## CLI primitives (`skills/scion/SKILL.md`, `reference/cli.md`)

```
scion init [--global|--machine]                     # create .scion
scion start <name> "<task>" [--type <template>]     # spawn; --attach | --branch | --workspace
scion list [--all] [--format json]                  # NAME/TEMPLATE/RUNTIME/PROJECT/STATUS/SESSION/CONTAINER
scion attach <name>                                 # interactive tmux
scion message <name> "..." [--interrupt]            # msg a running agent; --broadcast | --all
scion logs <name>
scion stop <name> [--rm] ; scion resume <name>      # --rm removes; resume [--attach]
scion delete <name> [--preserve-branch] ; scion delete --stopped
scion sync [to|from] <name>                         # workspace sync
scion templates {list|show|create|clone|delete|update-default}
scion config {list|get|set} [--global]
scion server start ; scion hub {enable|link}        # hub/workstation setup
```

Global flags: `--project/-g`, `--global`, `--profile/-p`, `--format`.

**The universal substrate is the shell.** Agents are containers with shells; they run CLIs themselves (`python`, `cat`, `git`, `scion`, …). There is **no scion-level "toolcall the summarizer" bridge** — the worker template tells the agent which command to run and it shells out. This is the MCP → SKILLS.md → `<cli> --help` arc made concrete.

---

## Harness capability matrix (`supported-harnesses.md`)

| Capability             | Gemini | Claude | OpenCode | Codex |
|------------------------|:------:|:------:|:--------:|:-----:|
| Resume                 |   ✅   |   ✅   |    ✅    |  ✅   |
| Resume w/ Prompt       |   ✅   |   ✅   |    ✅    |  ❌   |
| Interject              |   ✅   |   ✅   |    ✅    |  ✅   |
| Enqueue                |   ✅   |   ✅   |    ✅    |  ✅   |
| **Hooks**              |   ✅   |   ✅   |    ❌    |  ❌   |
| **OpenTelemetry**      |   ✅   |   ✅   |    ❌    |  ✅   |
| **System Prompt Override** | ✅ |   ✅   |    ❌    |  ❌   |

OpenCode is **experimental** and the weakest: no hooks, no system-prompt override, auth-file copied only at create time, no hook-driven notify (needs the plugin system). This is why the scion worker template stays **harness-agnostic** for now and OpenCode parity is a deferred follow-up (`sum-scion-opencode`).

---

## Implications for the summarizer

1. **Don't nest agents.** A naive "worker runs the full `summarizer` binary" nests an ACP sub-agent (`crates/summarizer-example-multiproject/src/main.rs:31` spawns `opencode acp`) inside an already-containerized scion agent — wasteful and it drags the opencode-in-container dependency in. The worker should *be* the summarizing agent; deterministic conformance stays in Rust via the frontmatter stamp/check tools (`sum-frontmatter`), not by re-spawning an agent.
2. **Worktree isolation fights read-mostly summarization.** N workers each writing into their own git branch → N branches to merge, but we want one shared OKF bundle dir. Resolve via a shared output mount (concepts.md hints at shared-workspace in hub mode) before committing to a shape.
3. **`--notify` is the reduce trigger.** Per-directory index assembly (OKF §6) and the context-seeded reduce pass fire as worker completions arrive — the orchestrator doesn't poll.
4. **scion sits above ACP, it doesn't replace it.** An agent in a container still speaks ACP to its harness. scion wraps ACP with orchestration; the summarizer's ACP transport stays.

---

## References

- Repo: https://github.com/GoogleCloudPlatform/scion · mirror `~/archive/GoogleCloudPlatform/scion/`
- Docs index: `docs-site/src/content/docs/` (`overview.md`, `concepts.md`, `philosophy.md`, `supported-harnesses.md`)
- Orchestrator/template authoring: `skills/team-creation/SKILL.md`; CLI skill: `skills/scion/SKILL.md`
- Examples: `examples/orchestration-basics/{fan-out-parallel,sequence}/`
- Tickets: `sum-scion-hybrid` (chosen, p3), `sum-scion-native` / `sum-scion-driver` (alternatives, p4), `sum-scion-opencode` (harness parity, p4). Architecture context: `doc/design.md`.
