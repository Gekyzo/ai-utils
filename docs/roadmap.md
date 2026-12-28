# Roadmap

`au` proposes AI-native counterparts to familiar command-line tools. These are new interfaces, not source-code ports or promises of GNU command compatibility. `auls`, `aucat`, `aufind`, and `audiff` are implemented. The companion [`auinit`](auinit.md) command creates the shared `.au.toml` configuration file. No delivery dates are set.

## GNU command counterparts

| GNU command | AU utility | Priority | Status | Intended capability |
| --- | --- | --- | --- | --- |
| `ls` | [`auls`](auls.md) | P0 | Implemented | Local directory listing and evidence-based project summary |
| `cat` | [`aucat`](aucat.md) | P0 | Implemented | Exact source ranges and heuristic structural outlines |
| `find` | [`aufind`](aufind.md) | P0 | Implemented | Ranked path and text discovery with explicit evidence |
| `diff` | [`audiff`](audiff.md) | P1 | Implemented | Git changes and declaration line evidence |
| `grep` | `augrep` | Unprioritized | Proposed | Symbol and semantic search |
| `sed` | `aused` | Unprioritized | Proposed | Structure-aware editing |
| `tail` | `autail` | Unprioritized | Proposed | Log aggregation |
| `du` | `audu` | Unprioritized | Proposed | Storage analysis |
| `env` | `auenv` | Unprioritized | Proposed | Safe environment discovery |
| `make` | `aumake` | Unprioritized | Proposed | Build diagnostics |

This inventory counts AU counterparts to GNU commands, not feature parity with those commands. The other six rows remain proposals. See the linked CLI guides for implemented behavior and [tools.md](tools.md) for concepts.

## Other command and execution concepts

| Existing interface | AU utility | Priority | Status | Intended capability |
| --- | --- | --- | --- | --- |
| Shell execution | `auexec` | P1 | Proposed | Structured execution feedback |
| `tree` | `autree` | Unprioritized | Proposed | Architectural mapping |
| `ps` | `aups` | Unprioritized | Proposed | Process relationships |
| `man` | `auman` | Unprioritized | Proposed | Machine-readable documentation |
| `git` | `augit` | Unprioritized | Proposed | Repository state |

These are tracked separately because they are not GNU command counterparts in the same sense as the first table. `auexec` has no single existing command equivalent.

## Near-term priorities

### P0: useful project discovery

1. **`auls` — implemented.** Maintain its bounded listing and project summary, with an optional scan cache outside the inspected directory. Keep its schema, evidence, warnings, and fixture tests aligned with the [CLI guide](auls.md).
2. **`aucat` — implemented.** Return exact source ranges or a compact, heuristic declaration outline. Keep literal source accessible through `--lines`, `--symbol`, and `--raw`.
3. **`aufind` — implemented.** Rank verified filename, path, and text matches with evidence. Ranking is lexical; semantic ranking and embeddings remain proposals.

The next P0 milestone is evaluation on agent tasks and stronger language-aware parsing and search where the measured results justify it.

### P1: changes and execution

1. **`audiff` — implemented.** Report tracked Git changes and declaration changes with diff line evidence. It does not infer callers or claim build and test results.
2. **`auexec` — proposed.** Return structured command output, exit status, and bounded execution diagnostics.

Further P1 work depends on evaluation of the implemented commands. The unprioritized concepts remain ideas, not scheduled work.

## Longer-term direction

1. **AU shell utilities:** expand only where a new command improves agent tasks in measured evaluations.
2. **Agent Runtime:** explore persistent indexing and semantic workspace queries after standalone CLI behavior is stable.
3. **Agent System Interface:** investigate standardized access to files, processes, networks, and services.
4. **Agent-native OS environment:** explore a userspace designed for autonomous agents.

The last three stages are research directions, not implemented components. The [research and validation plan](research.md) defines the agent-task measurements needed to judge whether these stages are worthwhile.
