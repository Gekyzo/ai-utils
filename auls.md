# `auls` CLI

`auls` is a read-only, local directory listing and project summary command. It makes no model or network calls and needs no daemon. The command is implemented in Rust; other au commands in [tools.md](tools.md) remain proposals.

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

`PATH` defaults to the current directory and is the scan root. Plain mode lists direct children, including hidden files. Project mode returns the `project`, `directories`, `entrypoints`, `configuration`, `generated`, `git`, and `evidence` sections. YAML is the default. JSON carries the same fields; both use [schema version 1](schema/auls-v1.schema.json). Text output presents the same findings for reading in a terminal.

## Listing latency benchmark

Measured on 27 December 2026 in Linux WSL2 (kernel 6.18.54.1, x86_64, Intel Core Ultra 7 255H), with GNU `ls` 9.4 and the `auls` 0.1.0 release binary built from this repository.

The [benchmark script](benchmarks/ls_vs_auls.py) creates a temporary tree with 1,000 files and 40 directories directly under the root. Each root directory contains 10 subdirectories, each holding 10 files: 5,000 files and 440 directories in total. The benchmarked listing commands inspect only the root's 1,040 direct entries. The 4,000 nested files are present in the fixture but are **not traversed** by plain `auls` or either `ls` command.

```bash
cargo build --release --offline
python3 benchmarks/ls_vs_auls.py --auls target/release/auls --csv benchmarks/results/ls_vs_auls.csv
```

The script runs `ls -A1 --color=never PATH`, `ls -Al --color=never PATH`, and `auls PATH --format text` with `LC_ALL=C`. It discards standard output to `/dev/null`, performs five warm-up runs per command, then measures 40 runs per command with randomized order (seed 42). Timing uses Python's `perf_counter_ns` around each subprocess, so process startup is included. The table gives the median and nearest-rank 95th percentile of these warm-cache runs; [raw timings](benchmarks/results/ls_vs_auls.csv) are in milliseconds.

| Command | Median | 95th percentile |
| --- | ---: | ---: |
| `ls -A1` | 1.481 ms | 1.812 ms |
| `ls -Al` | 3.077 ms | 3.924 ms |
| `auls --format text` | 3.235 ms | 3.716 ms |

`ls -A1` reports names only. `ls -Al` also queries metadata and is a closer latency comparison, although its output differs from `auls` text. This benchmark does not measure cold-cache behavior, project summaries, output usefulness, or agent-task performance.

The default inspection budget is 2,000 paths; the allowed range is 1–20,000. `complete: false` means some requested data could not be inspected. `truncated: true` means the path budget was reached. Unknown scalar facts use `null`; absence of a finding uses an empty list or map. Evidence values are inspected paths relative to `root`. Project summaries leave `architecture: null` because the current detectors cannot establish an architecture reliably.

## Current detectors

| Source | Reported facts |
|---|---|
| `pom.xml` | Maven; an explicit numeric Java version; Spring Boot when a direct Boot dependency is declared |
| `Cargo.toml` | Rust and Cargo |
| `package.json` | Existing files named by `main` or `bin` |
| `pyproject.toml` | Python, declared build backend, and script targets |
| `src/main/java` | Spring Boot class with an annotation and main method in the same class, within a bounded source scan |
| Conventional paths | Directory roles, configuration files, and generated directories when present |
| Git working-tree root | Branch, changed tracked files, and untracked files |

Manifest reads stop at 1 MiB and Java source reads at 256 KiB per file. Java source scanning uses a lightweight tokenizer that excludes comments and string literals; it does not resolve imports or dependencies. The scan does not follow symlinks or inspect outside the root. Mixed-language roots may yield `null` for conflicting scalar facts. Nested monorepo projects are not selected automatically.

Git is queried only when the scan root is the repository's working-tree root. `modified_files` counts distinct tracked paths with staged or unstaged changes; `untracked_files` counts distinct untracked paths. Git failures leave these counts unknown and add a warning.

## Exit status and validation

`0` means a parseable result, including one marked incomplete. `2` means invalid arguments or a missing/non-directory path. `3` means an unreadable root. `4` is reserved for an internal failure. Warnings are included in output; a root-level error is printed to standard error.

The fixture tests are in `tests/auls.rs`. Run `cargo fmt --check`, `cargo test`, and `git diff --check` before changing the CLI contract. No agent task performance improvement has been measured.
