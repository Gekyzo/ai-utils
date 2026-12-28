# Research and validation

## Prior work

These are starting points for evaluating agent-facing interfaces; they are not evidence that the utilities in this repository improve agent performance.

- https://arxiv.org/abs/2405.15793
- https://github.com/SWE-agent/SWE-agent
- https://aider.chat/docs/repomap.html — token-budgeted repository maps
- https://tree-sitter.github.io/tree-sitter/ — incremental parsing
- https://microsoft.github.io/language-server-protocol/ — semantic navigation
- https://github.com/BurntSushi/ripgrep — text search
- https://ast-grep.github.io/ — structural search and rewriting
- https://modelcontextprotocol.io/ — agent tool integration

## Evidence in this repository

`auls` has [fixture tests](../tests/auls.rs) for listings, project facts, partial results, Git state, symlinks, and output formats, plus [cache tests](../tests/cache.rs). The newer commands have [source, search, and Git diff fixtures](../tests/agent_commands.rs). The [listing latency benchmark](auls.md#listing-latency-benchmark) compares uncached plain `auls` text output with two GNU `ls` invocations on one warm-cache fixture; its [raw samples](../benchmarks/results/ls_vs_auls.csv) are checked in. A separate [cache benchmark](../benchmarks/cache.py) compares uncached scans, cache hits, and first fills. The [command latency benchmark](command-benchmarks.md) measures `aucat`, `aufind`, and `audiff` on a fixed fixture and includes [raw samples](../benchmarks/results/agent_commands.csv). These are command latency measurements, not agent-task evaluations.

## Illustrative token model
Traditional output = calls × average output tokens. Optimized output = traditional output × (1 − reduction fraction). Example: 40 calls × 2,500 tokens = 100,000 tokens; a hypothetical 75% reduction yields 25,000 tokens (4× output efficiency). Not a measured result; excludes reasoning, caching, repeated context and changes in call frequency.

## Experiment
The runnable [agent A/B benchmark](agent-benchmark.md) compares GNU `ls` and implemented `auls` on paired synthetic file inspection tasks. It records exact answer success, full-session model tokens, command traces, and descriptive intervals, and supports listing output and budget ablations. It needs an external model adapter; no agent trial results are checked in.

For a later, more realistic study, use Windows + WSL and realistic Java/Spring repositories. Compare the same model, task definitions, repository snapshots and permissions across:

1. Standard agent tools (control).
2. AI-native utilities via CLI or MCP.
3. AI-native utilities plus persistent workspace indexing.

Measure task success, total input/output tokens, tool calls, execution time, inference cost, repeated file reads, incorrect edits, context compactions and indexing overhead. Include cross-module changes, dependency analysis and architectural refactoring.

## Limitations

No valid agent-task benchmark results are included. The checked-in Gemini attempt logs contain adapter errors, not successful trials. `auls`, `aucat`, `aufind`, and `audiff` have fixture tests and command latency measurements; `auinit` creates an optional description file. The other utilities and persistent workspace remain proposals. Excessive compression may harm correctness. The token model above is hypothetical. See the [roadmap](roadmap.md) for priorities and command status.
