# au — AI-native computer interfaces

<img src="assets/au-icon.png" alt="Gold Au monogram with a terminal cursor on a dark square" width="96">

## Thesis
Traditional computer interfaces are optimized for human interaction or deterministic software execution. **AI agents represent a distinct class of computer users** whose performance may be improved through dedicated interfaces that maximize semantic information density, minimize interaction overhead and provide verifiable, context-aware execution.

The proposed deliverable is a **model-independent, open-source standard library of computer capabilities for AI agents**, analogous to GNU Coreutils. Utility names add `au` to the original command (`ls` → `auls`); `au` subcommands are a proposed workspace interface. `auls`, `aucat`, `aufind`, and `audiff` are runnable; `auinit` creates an optional shared `.au.toml` file. Local command latency benchmarks exist, but there are no valid agent-task performance results yet.

## Agent workflow and proposed ACI layer
Coding agents such as Codex CLI and Claude Code operate through a **harness** that manages context, permissions and orchestration. The model selects tools; the harness executes them locally; results return to the model. Typical discovery uses pwd, ls, find, rg, cat and git status. The agent reconstructs project knowledge from low-level outputs.

The proposed **ACI layer** uses `auls`, `aucat` and `aufind` in this discovery flow. Those standalone commands are implemented; the ACI integration layer is not.

![Proposed agent workflow: the ACI layer maps ls to auls, cat to aucat and find to aufind between the model and operating system. Execution feedback returns to the model.](docs/diagrams/proposed-agent-workflow.svg)

CLI, GUI, API and Agent-Computer Interface (ACI) are complementary abstractions. AI-native tools need not be AI-powered: deterministic parsers, indexes, compilers and language servers can expose useful semantic information without extra inference.

## Contents

- [tools.md](docs/tools.md): implemented command contracts and proposed utilities
- [auls.md](docs/auls.md): implemented CLI usage and current detector coverage
- [aucat.md](docs/aucat.md): exact source ranges and structural outlines
- [aufind.md](docs/aufind.md): ranked project discovery
- [audiff.md](docs/audiff.md): tracked Git change evidence
- [auinit.md](docs/auinit.md): optional description-file setup
- [roadmap.md](docs/roadmap.md): command inventory, implementation status and priorities
- [architecture.md](docs/architecture.md): middleware, persistent workspace and technology choices
- [research.md](docs/research.md): evidence, benchmark design and limitations
- [agent-benchmark.md](docs/agent-benchmark.md): runnable agent A/B protocol for GNU `ls` and `auls`
- [command-benchmarks.md](docs/command-benchmarks.md): local latency measurements for `aucat`, `aufind`, and `audiff`
