# Proposed architecture

Do not replace Unix utilities or build a new OS initially. Introduce middleware with deterministic operations and adapters for different coding agents.

```mermaid
flowchart TD
 A[Codex CLI / Claude Code / other agents] --> B[CLI / MCP / JSON-RPC adapters]
 B --> C[Agent-native system layer]
 C --> D[Filesystem / code intelligence / process manager]
 C --> E[Execution engine / context manager / security policy]
 D --> F[AST / LSP / local index / OS APIs]
 E --> F
 F --> G[Linux / WSL / Windows / macOS]
```

| Component | Candidate |
|---|---|
| Core | Rust |
| CLI | Clap |
| Parsing | Tree-sitter |
| Code intelligence | LSP |
| Search | Ripgrep / Tantivy |
| Persistence | SQLite |
| Graph | Petgraph |
| File monitoring | Notify |
| Semantic search | Optional local embeddings |
| Integration | MCP |
| Observability | OpenTelemetry |

Rust is proposed for portability, performance, memory safety and standalone distribution.

## Persistent workspace daemon
A filesystem watcher maintains symbol indexes, dependency graphs, project state and execution history. Multiple agents query this shared knowledge subject to access controls. The workspace becomes a queryable model rather than merely a collection of files.

```mermaid
flowchart TD
 F[Workspace files] --> W[Filesystem watcher] --> K[Persistent workspace knowledge]
 K --> A[Agent A]
 K --> B[Agent B]
 K --> C[Agent C]
```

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

Prefer deterministic tools over nested LLM calls where feasible. MCP standardizes exposure, not the efficiency of underlying tools.
