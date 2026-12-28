# Tool concepts

Utility names use the `au` prefix followed by an existing command name. `auexec` covers structured shell execution. `auls`, `aucat`, `aufind`, `audiff`, and the [`auinit`](auinit.md) setup command are implemented. The [roadmap](roadmap.md) tracks priorities.

| Existing | AU utility | Status | Purpose |
| --- | --- | --- | --- |
| ls | [auls](auls.md) | Implemented | Context-aware directory listing |
| cat | [aucat](aucat.md) | Implemented | Exact source ranges and structural outline |
| find | [aufind](aufind.md) | Implemented | Ranked lexical project discovery |
| diff | [audiff](audiff.md) | Implemented | Tracked Git change evidence |
| grep | augrep | Proposed | Symbol and semantic search |
| tree | autree | Proposed | Architectural mapping |
| sed | aused | Proposed | Structure-aware editing |
| ps | aups | Proposed | Process relationships |
| tail | autail | Proposed | Log aggregation |
| man | auman | Proposed | Machine-readable documentation |
| du | audu | Proposed | Storage analysis |
| env | auenv | Proposed | Safe environment discovery |
| git | augit | Proposed | Repository state |
| make | aumake | Proposed | Build diagnostics |
| shell execution | auexec | Proposed | Structured execution feedback |

## Implemented command contracts

`auls --context project` reports supported language, framework and build facts, conventional directories, entrypoints, configuration, generated directories, Git state and evidence. It leaves `project.architecture` as `null`. See [auls.md](auls.md).

`aucat FILE --outline` lists detected declarations and their source line spans. `aucat FILE --symbol NAME` returns matching declarations and literal source text; `--lines START:END` returns an exact inclusive range. Declaration detection uses syntax heuristics, so outlines may miss or misidentify symbols. See [aucat.md](aucat.md).

`aufind QUERY --root DIR` ranks file locations using matched filename, path and text terms. Every result includes the matches that contributed to its score and, when found, an exact source line and excerpt. It does not answer natural-language questions semantically or infer relationships. See [aufind.md](aufind.md).

`audiff --root DIR --base HEAD` compares a commit with the current tracked working tree, including staged changes. It returns file changes and added, removed or changed declaration lines with old and new line numbers. Build and test validation is explicitly `not_run`. See [audiff.md](audiff.md).

## Proposed contracts

The following examples are design concepts and cannot be run from this repository.

`augrep` may use a language server or index for symbol search; `aused` may edit syntax nodes with source verification; `auexec` may return bounded command output, exit status, and execution diagnostics. None has a settled CLI contract.

## Optimization objectives

Token consumption, context relevance, semantic understanding, tool-call latency, autonomous decisions, reliability, capability discoverability and verification. Optimize useful information per token, while preserving exact-source access.
