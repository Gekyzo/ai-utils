# Research and validation

## Prior work
The conversation referenced SWE-agent (2024), which studies Agent-Computer Interfaces. It quoted a historical comparison of 11.0% versus 21.7% task resolution on a subset of 300 SWE-bench Lite tasks using GPT-4 Turbo (approximately 97% relative improvement). These figures are preserved as claims from the conversation, not independently verified in this export.

- https://arxiv.org/abs/2405.15793
- https://github.com/SWE-agent/SWE-agent
- https://aider.chat/docs/repomap.html — token-budgeted repository maps
- https://tree-sitter.github.io/tree-sitter/ — incremental parsing
- https://microsoft.github.io/language-server-protocol/ — semantic navigation
- https://github.com/BurntSushi/ripgrep — text search
- https://ast-grep.github.io/ — structural search and rewriting
- https://modelcontextprotocol.io/ — agent tool integration

## Illustrative token model
Traditional output = calls × average output tokens. Optimized output = traditional output × (1 − reduction fraction). Example: 40 calls × 2,500 tokens = 100,000 tokens; a hypothetical 75% reduction yields 25,000 tokens (4× output efficiency). Not a measured result; excludes reasoning, caching, repeated context and changes in call frequency.

## Experiment
Use Windows + WSL and realistic Java/Spring repositories. Compare the same model, task definitions, repository snapshots and permissions across:
A. Standard agent tools (control).
B. AI-native utilities via CLI or MCP.
C. AI-native utilities plus persistent workspace indexing.

Measure task success, total input/output tokens, tool calls, execution time, inference cost, repeated file reads, incorrect edits, context compactions and indexing overhead. Include cross-module changes, dependency analysis and architectural refactoring.

## MVP priorities
P0: `auls` (implemented), `aucat` and `aufind` (proposed). P1: `audiff`, `auexec` (proposed).

## Roadmap
1. au: AI-native shell utilities.
2. Agent Runtime: persistent indexing and semantic queries.
3. Agent System Interface: standardized files, processes, networks and services.
4. Agent-native OS environment: userspace designed for autonomous agents.

## Limitations
No local agent traces or agent-task benchmarks were inspected. `auls` now has a CLI implementation and fixture tests; other tools and performance targets remain conceptual. Excessive compression may harm correctness. The export is a structured consolidation, not a verbatim transcript; interactive diagrams and simulator are represented as Markdown/Mermaid and formulas.
