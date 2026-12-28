# au — AI-native computer interfaces

<img src="assets/au-icon.png" alt="Gold Au monogram with a terminal cursor on a dark square" width="96">

## Thesis
Traditional computer interfaces are optimized for human interaction or deterministic software execution. **AI agents represent a distinct class of computer users** whose performance may be improved through dedicated interfaces that maximize semantic information density, minimize interaction overhead and provide verifiable, context-aware execution.

The proposed deliverable is a **model-independent, open-source standard library of computer capabilities for AI agents**, analogous to GNU Coreutils. Utility names add `au` to the original command (`ls` → `auls`); `au` subcommands are a proposed workspace interface. **`auls` is the only implemented listing utility**; `auinit` creates its optional shared `.au.toml` file. Local listing and cache latency benchmarks exist, but no agent-task performance benchmark has been run.

## Agent workflow and proposed ACI layer
Coding agents such as Codex CLI and Claude Code operate through a **harness** that manages context, permissions and orchestration. The model selects tools; the harness executes them locally; results return to the model. Typical discovery uses pwd, ls, find, rg, cat and git status. The agent reconstructs project knowledge from low-level outputs.

The proposed **ACI layer** replaces `ls`, `cat` and `find` in this discovery flow with `auls`, `aucat` and `aufind`. `auls` is implemented; `aucat` and `aufind` remain proposals.

![Proposed agent workflow: the ACI layer maps ls to auls, cat to aucat and find to aufind between the model and operating system. Execution feedback returns to the model.](docs/diagrams/proposed-agent-workflow.svg)

CLI, GUI, API and Agent-Computer Interface (ACI) are complementary abstractions. AI-native tools need not be AI-powered: deterministic parsers, indexes, compilers and language servers can expose useful semantic information without extra inference.

## Contents

- [tools.md](docs/tools.md): proposed utilities and example contracts
- [auls.md](docs/auls.md): implemented CLI usage and current detector coverage
- [auinit.md](docs/auinit.md): optional description-file setup
- [roadmap.md](docs/roadmap.md): command inventory, implementation status and priorities
- [architecture.md](docs/architecture.md): middleware, persistent workspace and technology choices
- [research.md](docs/research.md): evidence, benchmark design and limitations
- [agent-benchmark.md](docs/agent-benchmark.md): runnable agent A/B protocol for GNU `ls` and `auls`
