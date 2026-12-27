# au — AI-native computer interfaces
Conversation context, 27 December 2026

## Original user thesis
“I want to understand the current way of work of the ai coding agents ok my local computer. I hace the thesis that maybe the current existing tools such as cat, ls, find are not optimized for the ai age, and they some tools can be redesigned from scratch putting ai models in the centre”

## Research thesis
Traditional computer interfaces are optimized for human interaction or deterministic software execution. AI agents represent a distinct class of computer users whose performance may be improved through dedicated interfaces that maximize semantic information density, minimize interaction overhead and provide verifiable, context-aware execution.

The proposed deliverable is a model-independent, open-source standard library of computer capabilities for AI agents, analogous to GNU Coreutils. The reserved command name is `au`: utility names add `au` to the original command (`ls` → `auls`), and workspace queries use `au` subcommands. All designs are proposals, not implemented or benchmarked software.

## Current agent workflow
Coding agents such as Codex CLI and Claude Code operate through a harness that manages context, permissions and orchestration. The model selects tools; the harness executes them locally; results return to the model. Typical discovery uses pwd, ls, find, rg, cat and git status. The agent reconstructs project knowledge from low-level outputs.

```mermaid
flowchart TD
 U[User instructions] --> H[Agent harness] --> M[LLM] --> T[Shell / file tools / MCP / Git] --> O[Operating system]
 O -->|Execution feedback| M
```

CLI, GUI, API and Agent-Computer Interface (ACI) are complementary abstractions. AI-native tools need not be AI-powered: deterministic parsers, indexes, compilers and language servers can expose useful semantic information without extra inference.

## Contents
- tools.md: proposed utilities and example contracts
- architecture.md: middleware, persistent workspace and technology choices
- research.md: evidence, benchmark design, roadmap and limitations
