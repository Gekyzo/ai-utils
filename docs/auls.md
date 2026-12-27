# `auls` CLI

`auls` is a read-only, local directory listing and project summary command. It makes no model or network calls and needs no daemon. The companion [`auinit`](auinit.md) command creates an optional description file; other au commands in [tools.md](tools.md) remain proposals.

## Build and run

```bash
cargo build
cargo test
cargo run -- .
cargo run -- . --context project
cargo run -- . --context project --format json
```

After installation with `cargo install --path .`, use `auls` in place of `cargo run --`. Add `--offline` to Cargo commands when dependencies are already cached and network access is unavailable.

```text
auls [PATH] [--context project] [--format yaml|json|text] [--max-entries N]
```

`PATH` defaults to the current directory. The output `root` is its canonical absolute path. Plain mode lists direct children, including hidden files, in `entries`. Directories appear first, symlinks and other entries next, and files last; names are sorted within each group. Each entry has `name`, `path`, and `kind`, plus `target` when a symlink target can be read and `description` when one is declared. Project mode replaces `entries` with `project`, `directories`, `entrypoints`, `configuration`, `generated`, `git`, and `evidence`. Both modes include `schema_version`, `root`, `complete`, `truncated`, and `warnings`. YAML is the default; JSON has the same fields. The structured output follows [schema version 2](../schema/auls-v2.schema.json). Text output is a human-readable summary and omits some structured metadata, including `complete`, `truncated`, and warning paths.

## Describing entries

Run `auinit [PATH]` to create an empty `.auls.toml` and print a prompt for an LLM, or create the file yourself. An empty file is valid and supplies no descriptions. Keys under `[descriptions]` are child names, for files and directories alike:

```toml
[descriptions]
src = "Application source and CLI implementation"
"Cargo.toml" = "Rust package manifest and dependencies"
```

For `src/lib.rs`, write its description in `src/.auls.toml`, then run `auls src`. Plain listings read only the `.auls.toml` in the requested directory, when it is a regular file included in the entry budget. They do not read description files in child directories. Unknown keys are ignored, and entries without a declared description omit the field. Descriptions appear in YAML and JSON and as a third tab-separated column in text output. Each description must be a nonempty, single line of at most 240 characters; the file has a 64 KiB read limit. Invalid or unreadable description files produce warnings and `complete: false`. Project mode does not read `.auls.toml`.

In a terminal, the `kind` value is bright blue (ANSI 94) for directories and bright green (ANSI 92) for files in YAML and text output. In YAML, `complete` is bright green when `true` and bright red (ANSI 91) when `false`. Other values use the terminal's default color. Redirected output, JSON, `NO_COLOR`, and `TERM=dumb` remain uncolored.

For example, a project root containing a valid `Cargo.toml` can report `project.language: Rust` and `project.build: Cargo`, with `Cargo.toml` listed as evidence. Plain mode does not parse the manifest. Project mode does not return the plain listing.

## Listing latency benchmark

Measured on 27 December 2026 in Linux WSL2 (kernel 6.18.54.1, x86_64, Intel Core Ultra 7 255H), with GNU `ls` 9.4 and the `auls` 0.1.0 release binary built from this repository.

The [benchmark script](../benchmarks/ls_vs_auls.py) creates a temporary tree with 1,000 files and 40 directories directly under the root. Each root directory contains 10 subdirectories, each holding 10 files: 5,000 files and 440 directories in total. The benchmarked listing commands inspect only the root's 1,040 direct entries. The 4,000 nested files are present in the fixture but are **not traversed** by plain `auls` or either `ls` command.

```bash
cargo build --release --offline
python3 benchmarks/ls_vs_auls.py --auls target/release/auls --csv benchmarks/results/ls_vs_auls.csv
```

The script runs `ls -A1 --color=never PATH`, `ls -Al --color=never PATH`, and `auls PATH --format text` with `LC_ALL=C`. It discards standard output to `/dev/null`, performs five warm-up runs per command, then measures 40 runs per command with randomized order (seed 42). Timing uses Python's `perf_counter_ns` around each subprocess, so process startup is included. The table gives the median and nearest-rank 95th percentile of these warm-cache runs; [raw timings](../benchmarks/results/ls_vs_auls.csv) are in milliseconds.

| Command | Median | 95th percentile |
| --- | ---: | ---: |
| `ls -A1` | 1.481 ms | 1.812 ms |
| `ls -Al` | 3.077 ms | 3.924 ms |
| `auls --format text` | 3.235 ms | 3.716 ms |

`ls -A1` reports names only. `ls -Al` also queries metadata and is a closer latency comparison, although its output differs from `auls` text. The recorded result is specific to this machine and fixture. This benchmark does not measure cold-cache behavior, project summaries, output usefulness, or agent-task performance.

The default inspection budget is 2,000 distinct paths; the allowed range is 1–20,000. `complete: false` means the scan emitted a warning, including for unreadable data, invalid manifests, a reached budget, or detached Git HEAD. `truncated: true` means the path budget was reached. Unknown scalar facts use `null`; absence of a finding uses an empty list or map. Evidence values are inspected paths relative to `root`. Python entrypoint values are declared import targets rather than file paths. Project summaries leave `architecture: null` because the current detectors do not establish an architecture.

## Current detectors

| Source | Reported facts |
|---|---|
| `pom.xml` | Maven; an explicit numeric Java version; Spring Boot when a direct Boot dependency is declared |
| `Cargo.toml` | Rust and Cargo |
| `package.json` | Existing files named by `main` or `bin`; no Node.js language or build claim |
| `pyproject.toml` | Python, declared build backend, and declared `project.scripts` targets |
| `src/main/java` | Spring Boot class with an annotation and main method in the same class, within a bounded source scan |
| Conventional paths | Directory roles, configuration files, and generated directories when present |
| Git working-tree root | Branch, changed tracked files, and untracked files |

Manifest reads stop at 1 MiB and Java source reads at 256 KiB per file. Java source scanning uses a lightweight tokenizer that excludes comments and string literals; it does not resolve imports or dependencies. Project detection checks known paths under the scan root and traverses `src/main/java` to a bounded depth. It does not follow symlinked children or automatically select nested monorepo projects. Mixed-language roots may yield `null` for conflicting scalar facts.

Git is queried only when the scan root is the repository's working-tree root. `modified_files` counts distinct tracked paths with staged or unstaged changes; `untracked_files` counts distinct untracked paths. A detached HEAD gives `branch: null` and a warning. A non-repository or nested scan root reports `state: not_repository` and null counts. Failures to start Git or read status report `state: unavailable`, null counts, and a warning.

## Exit status and validation

`0` means a parseable result, including one marked incomplete. `2` means invalid arguments or a missing/non-directory path. `3` means an unreadable root. `4` is reserved for an internal failure. Warnings are included in output; a root-level error is printed to standard error.

The fixture tests are in `tests/auls.rs`. Run `cargo fmt --check`, `cargo test`, and `git diff --check` before changing the CLI contract. No agent task performance improvement has been measured.
