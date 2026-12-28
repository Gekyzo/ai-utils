# Proposed architecture

The current implementation has standalone Rust CLIs for `auls`, `aucat`, `aufind`, and `audiff`. `auls` has bounded filesystem inspection, optional Git queries, and a validated local scan cache. The newer commands use bounded file reads, lexical discovery, and Git diff inspection. There is no daemon, index, language server integration, or agent adapter. The middleware and workspace components below are proposals.

![Proposed architecture: coding agents use adapters to reach an agent-native system layer, which connects to code intelligence and execution services backed by local indexes and operating system APIs.](diagrams/proposed-architecture.svg)

| Component | Technology | Status |
|---|---|---|
| `auls` core | Rust | Implemented |
| `auls` CLI arguments | Clap | Implemented |
| `auls` manifests and output | TOML crate, local XML/JSON readers and YAML/JSON renderers | Implemented |
| `auls` scan cache | Versioned files under the user's cache directory; filesystem metadata validation | Implemented |
| `aucat` source access | Exact UTF-8 ranges and heuristic declaration outline | Implemented |
| `aufind` project search | Bounded lexical path and text search | Implemented |
| `audiff` change inspection | Bounded Git diff and declaration line evidence | Implemented |
| Code parsing | Tree-sitter | Proposed |
| Code intelligence | LSP | Proposed |
| Search | Ripgrep / Tantivy | Proposed |
| Persistence | SQLite | Proposed |
| Graph | Petgraph | Proposed |
| File monitoring | Notify | Proposed |
| Semantic search | Optional local embeddings | Proposed |
| Integration | MCP | Proposed |
| Observability | OpenTelemetry | Proposed |

The proposed direction is middleware with deterministic operations and adapters for different coding agents. It does not require replacing Unix utilities or building a new OS first.

## Proposed persistent workspace daemon

A filesystem watcher would maintain symbol indexes, dependency graphs, project state and execution history. Multiple agents could query this shared knowledge subject to access controls. No watcher or persistent workspace is implemented.

![Proposed persistent workspace: a filesystem watcher updates shared knowledge from workspace files for three agents.](diagrams/proposed-persistent-workspace.svg)

```bash
au project overview
au project architecture
au project dependencies
au project entrypoints
au project capabilities
au code callers UserService.create
au code impact UserService.create
au code implementations PaymentProvider
au runtime services
au runtime ports
au runtime health
au context changes --since last-session
```

These are illustrative commands; there is no `au` executable in this repository.

Prefer deterministic tools over nested LLM calls where feasible. MCP standardizes exposure, not the efficiency of underlying tools.
