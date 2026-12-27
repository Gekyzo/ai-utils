# Roadmap

`au` proposes AI-native counterparts to familiar command-line tools. These are new interfaces, not source-code ports or promises of GNU command compatibility. **`auls` is the only implemented GNU counterpart.** The companion [`auinit`](auinit.md) command creates the shared `.au.toml` configuration file. The remaining names below are proposals. No delivery dates are set.

## GNU command counterparts

| GNU command | AU utility | Priority | Status | Intended capability |
| --- | --- | --- | --- | --- |
| `ls` | [`auls`](auls.md) | P0 | Implemented | Local directory listing and evidence-based project summary |
| `cat` | `aucat` | P0 | Proposed | Selective, structured file reading |
| `find` | `aufind` | P0 | Proposed | Project-aware discovery |
| `diff` | `audiff` | P1 | Proposed | Semantic change analysis |
| `grep` | `augrep` | Unprioritized | Proposed | Symbol and semantic search |
| `sed` | `aused` | Unprioritized | Proposed | Structure-aware editing |
| `tail` | `autail` | Unprioritized | Proposed | Log aggregation |
| `du` | `audu` | Unprioritized | Proposed | Storage analysis |
| `env` | `auenv` | Unprioritized | Proposed | Safe environment discovery |
| `make` | `aumake` | Unprioritized | Proposed | Build diagnostics |

This inventory counts AU counterparts to GNU commands, not feature parity with those commands. The first implemented counterpart is `auls`; the other nine rows have no implementation in this repository. See [tools.md](tools.md) for illustrative contracts and [auls.md](auls.md) for actual CLI behavior.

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
2. **`aucat` — proposed.** Define a selective reading contract that can return exact source ranges and a compact structural outline. Preserve access to the original text so summaries can be checked.
3. **`aufind` — proposed.** Define project-aware discovery with ranked locations and explicit evidence. Establish how results are validated before adding semantic ranking or optional embeddings.

The next P0 milestone is a documented, tested `aucat` contract and implementation, followed by `aufind`. Each command should have a runnable CLI, examples from actual output, and focused fixtures before its status changes to implemented.

### P1: changes and execution

1. **`audiff` — proposed.** Report source changes and evidence for any impact claims. Compilation and test results must come from actual runs.
2. **`auexec` — proposed.** Return structured command output, exit status, and bounded execution diagnostics.

P1 depends on stable command contracts and evaluation of the P0 tools. The unprioritized concepts remain ideas, not scheduled work.

## Longer-term direction

1. **AU shell utilities:** expand only where a new command improves agent tasks in measured evaluations.
2. **Agent Runtime:** explore persistent indexing and semantic workspace queries after standalone CLI behavior is stable.
3. **Agent System Interface:** investigate standardized access to files, processes, networks, and services.
4. **Agent-native OS environment:** explore a userspace designed for autonomous agents.

The last three stages are research directions, not implemented components. The [research and validation plan](research.md) defines the agent-task measurements needed to judge whether these stages are worthwhile.
