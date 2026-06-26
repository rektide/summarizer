# Summarizer — design axes

The summarizer's orchestration/architecture space, captured as five **independent axes** that compose into a coherent whole. Each axis has a ticket (or a few). This doc is the map; the tickets are the detail.

Status: exploratory. The single highest-confidence extraction is `sum-frontmatter`; the rest lay out options to be sequenced.

---

## The five axes

| Axis | Ticket | Prio | One-liner |
|------|--------|------|-----------|
| **output format** | `sum-frontmatter` | **1** | stamp/check alter-er toolkit — mutate & validate OKF frontmatter, deterministically, no agents. |
| **addressing** | `sum-locator` | 2 | URL scheme + multi-granularity aliases so citations point at exact source spans (line/chapter/para/timestamp). |
| **prompts** | `sum-prompter` | 2 | emit prompts as inspectable artifacts; execution decoupled and swappable. The "low-key orchestrator" dial. |
| **interface** | `sum-mcp` | 3 | invert control: agent calls summarizer as MCP tool, reads summaries as MCP resources. |
| **execution model** | `sum-phases` | 3 | discover→plan→summarize→reduce→link→index→validate; pre-init mode = first two phases only. |

Plus the **OKF output contract** axis: `sum-okf` (the format we emit), with `sum-okf-types` / `sum-okf-vocabs` for type guidance.

And the **orchestration backend** axis (scion): `sum-scion-hybrid` (chosen shape, now p3 after the agent-nesting reframe), with `sum-scion-native` / `sum-scion-driver` as parked alternatives and `sum-scion-opencode` as deferred harness parity. Scion context: `doc/discovery/scion.md`.

---

## How they compose

The axes aren't rivals; they're layers that interlock:

```
 sum-phases  ──drives──▶  sum-prompter   (each phase emits a prompt set)
 sum-prompter ──cites──▶  sum-locator    (prompts carry locator refs)
 outputs      ──stamped─▶ sum-frontmatter (conformance, no nested agents)
 everything   ──served──▶ sum-mcp        (tools + resources, one URL space)
 summarize-phase ──backend──▶ scion / ACP (swappable, no nesting)
```

- **phases** drives **prompter**: each phase (discover/plan/summarize/reduce/link/index/validate) has its own prompt strategy.
- prompts **cite** through **locator**: a summary's claims point at exact spans.
- outputs get **frontmatter**-stamped/checked: deterministic OKF §9 conformance, decoupled from whatever agent wrote the body.
- **mcp** exposes it all: locator URLs *are* MCP resource URIs, so "a citation links to a span" and "an agent reads a resource" are one mechanism.
- the **summarize phase** can run locally (ACP) or fan out (scion); the rest stay local. One pipeline, mixed backends.

The single-process summarizer becomes "all phases, local backend" — the default. Scion/MCP/pre-init are opt-in escalations.

---

## Core axis: `sum-frontmatter` (the one to do first)

A standalone **frontmatter alter-er toolkit** — mutate, wrap, validate YAML frontmatter on markdown, OKF-aware. High priority because it's the lowest-risk, highest-reuse piece: not coupled to ACP, scion, or any agent; the conformance backbone for `sum-okf`; the seam between "an agent wrote markdown" and "that markdown is a conformant OKF concept".

Flagship ops: **`stamp`** (wrap body / merge frontmatter, idempotent) and **`check`** (validate OKF §9: parseable YAML, non-empty `type`, §6/§7 reserved-file structure; CI-friendly exit code). Plus the general alter-er set: `get`/`set`/`del`/`keys`/`strip`/`split`. Ships as its own crate **and** as `summarizer fm <op>` subcommands. Relocates the `sum-okf` conformance-check deliverable here.

This is what a scion worker shells out to instead of running the full summarizer — avoiding the agent-nesting flaw (see `doc/discovery/scion.md` §Implications).

---

## Two design seams to settle early

These cut across axes and will shape everything downstream:

1. **Locator canonical extent unit** (`sum-locator`). Bytes (universal, fragile under edits) vs logical units (stable, needs a per-format parser). Proposed: *both* — logical aliases over byte extents, with a re-anchoring step on change. The answer fixes the citation format, the MCP resource scheme, and the sidecar layout.
2. **Prompter-as-orchestrator dial** (`sum-prompter` × `sum-phases`). How much sequencing lives in the prompter vs the executor decides whether it's "just a generator" or a real (if lightweight) orchestrator. Pin before both tickets lay claim to "ordering the work".

---

## Open architecture questions

- Does **mcp** eventually supersede the ACP path, or do they coexist as two interfaces over one core?
- Where do **phases** artifacts live (`.okf/pipeline/<phase>/…`?) and how do phases declare inputs/outputs — a tiny DAG manifest, or convention?
- **Bundle boundary** for `sum-pubsum`'s exploded `.summary/` dirs: nested OKF bundle or concepts within the parent? (Coordinate across `sum-okf`, `sum-pubsum`, `sum-phases`.)
- Scion **shared-output story**: how do N isolated workers write into one OKF bundle dir without merging N branches? (See `doc/discovery/scion.md`.)

---

## Ticket index

**OKF output:** `sum-okf` (p1), `sum-okf-types` (p2), `sum-okf-vocabs` (p3)
**Axes:** `sum-frontmatter` (p1), `sum-locator` (p2), `sum-prompter` (p2), `sum-mcp` (p3), `sum-phases` (p3)
**Scion:** `sum-scion-hybrid` (p3), `sum-scion-native` (p4), `sum-scion-driver` (p4), `sum-scion-opencode` (p4)
**Absorb:** `sum-pubsum` (p1)

Related: `doc/discovery/scion.md`, `doc/discovery/opencode-vs-acp.md`.
