# `auls` CLI

`auls` is a local directory listing and project summary command. It does not modify the inspected directory, make model or network calls, or need a daemon. By default it writes a validated scan cache under the user's cache directory. The companion [`auinit`](auinit.md) command creates an optional shared configuration file; other au commands in [tools.md](tools.md) remain proposals.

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
auls [PATH] [--context project] [--format yaml|json|text] [--max-entries N] [--cache auto|off] [--cache-status]
```

`PATH` defaults to the current directory. The output `root` is its canonical absolute path. Plain mode lists direct children, including hidden files, in `entries`. Directories appear first, symlinks and other entries next, and files last; names are sorted within each group. Each entry has `name`, `path`, and `kind`, plus `target` when a symlink target can be read and `description` when one is declared. Project mode replaces `entries` with `project`, `directories`, `entrypoints`, `configuration`, `generated`, `git`, and `evidence`. Both modes include `schema_version`, `root`, `complete`, `truncated`, and `warnings`. YAML is the default; JSON has the same fields. The structured output follows [schema version 2](../schema/auls-v2.schema.json). Text output is a human-readable summary and omits some structured metadata, including `complete`, `truncated`, and warning paths.

## Agent setup and output use

The structured output is useful for agent orientation: `kind` distinguishes files from directories and symlinks, `path` gives a usable relative path, and optional descriptions can explain local roles. Project mode adds bounded, evidence-backed facts. Treat descriptions as hints, not verified file contents. A plain listing is one directory deep; project mode does not include its `entries`. Check `complete`, `truncated`, and `warnings` before treating either result as exhaustive. For scripts and tool adapters, use `--format json`; YAML is also readable by an LLM. Text is more compact but drops some reliability metadata. None of the current benchmarks establishes that this output improves agent task success or token use.

To prefer `auls` in a coding agent, install the CLI with `cargo install --path .`, then put a concrete instruction in the repository's `AGENTS.md` or the agent's equivalent project instructions. This repository's [AGENTS.md](../AGENTS.md#agent-file-discovery) does so. An instruction can say:

```text
When you need to list a directory during project exploration, run
auls PATH --format json instead of ls. For initial project orientation,
run auls . --context project --format json, then auls . --format json
to see direct children. Check complete, truncated, and warnings.
Use rg --files for recursive file discovery.
```

If the binary is not installed, use `cargo run --quiet --bin auls -- PATH --format json` from the repository root. Instructions steer model tool choice but cannot guarantee it. A harness that needs deterministic routing can expose a `list_directory` tool backed by `auls` and route directory-list requests to it; this repository does not yet include such an adapter. Keep other shell tools available for tasks outside `auls`'s listing contract.

## Describing entries

Run `auinit [PATH]` to create an empty `.au.toml` and print a prompt for an LLM, or create the file yourself. This file is shared configuration for future au commands; `auls` uses its optional `[descriptions]` table. An empty file or one with other sections only supplies no descriptions. Keys under `[descriptions]` are child names, for files and directories alike:

```toml
[descriptions]
src = "Application source and CLI implementation"
"Cargo.toml" = "Rust package manifest and dependencies"
```

For `src/lib.rs`, write its description in `src/.au.toml`, then run `auls src`. Plain listings read only the `.au.toml` in the requested directory, when it is a regular file included in the entry budget. They do not read configuration files in child directories. Other sections and unknown keys are ignored, and entries without a declared description omit the field. Descriptions appear in YAML and JSON and as a third tab-separated column in text output. Each description must be a nonempty, single line of at most 240 characters; the file has a 64 KiB read limit. Invalid or unreadable configuration files produce warnings and `complete: false`. Project mode does not read `.au.toml`.

If you already have `.auls.toml` files, rename each one to `.au.toml`. The old name is no longer read for descriptions.

## Scan cache

`--cache auto` is the default. The first successful, complete scan writes a versioned cache entry in `$XDG_CACHE_HOME/au` or `~/.cache/au`. Cache files are outside the inspected directory. A later run validates recorded filesystem metadata and either uses the entry or rescans and replaces it. Project mode queries Git status on every run, including cache hits. Incomplete results are never cached. Cache failures silently fall back to a scan. Cache entries are separate for the path, mode, and entry limit.

Use `--cache off` to scan without reading or writing cache entries. Add `--cache-status` to print `hit`, `miss`, or `disabled` to standard error. The cache uses metadata such as file size and modification time, so external changes that preserve all recorded metadata may escape invalidation. The cache contains listing and project facts; treat the user's cache directory as private.

Run the [cache benchmark](../benchmarks/cache.py) after building a release binary:

```bash
cargo build --release --offline
python3 benchmarks/cache.py --auls target/release/auls --csv benchmarks/results/cache.csv
```

The script warms the filesystem, times one first cache fill per mode, then runs 40 uncached and 40 cached calls per mode in randomized order (seed 42). It discards standard output; Python's `perf_counter_ns` measures each subprocess, including startup and cache validation. On 27 December 2026 on the machine described below, a 1,000-file root with 400 Java files gave warm median latencies of 4.669 ms uncached versus 3.589 ms cached for plain listings, and 50.468 ms versus 44.738 ms for project summaries. The first cache fills took 23.537 ms and 58.042 ms respectively. These are one fixture's timings; [raw samples](../benchmarks/results/cache.csv) support recalculating the median and 95th percentile.

In a terminal, the `kind` value is bright blue (ANSI 94) for directories and bright green (ANSI 92) for files in YAML and text output. In YAML, `complete` is bright green when `true` and bright red (ANSI 91) when `false`. Other values use the terminal's default color. Redirected output, JSON, `NO_COLOR`, and `TERM=dumb` remain uncolored.

For example, a project root containing a valid `Cargo.toml` can report `project.language: Rust` and `project.build: Cargo`, with `Cargo.toml` listed as evidence. Plain mode does not parse the manifest. Project mode does not return the plain listing.

## Listing latency benchmark

Measured on 27 December 2026 in Linux WSL2 (kernel 6.18.54.1, x86_64, Intel Core Ultra 7 255H), with GNU `ls` 9.4 and the `auls` 0.1.0 release binary built from this repository.

The [benchmark script](../benchmarks/ls_vs_auls.py) creates a temporary tree with 1,000 files and 40 directories directly under the root. Each root directory contains 10 subdirectories, each holding 10 files: 5,000 files and 440 directories in total. The benchmarked listing commands inspect only the root's 1,040 direct entries. The 4,000 nested files are present in the fixture but are **not traversed** by plain `auls` or either `ls` command.

```bash
cargo build --release --offline
python3 benchmarks/ls_vs_auls.py --auls target/release/auls --csv benchmarks/results/ls_vs_auls.csv
```

The script runs `ls -A1 --color=never PATH`, `ls -Al --color=never PATH`, and `auls PATH --format text --cache off` with `LC_ALL=C`. It discards standard output to `/dev/null`, performs five warm-up runs per command, then measures 40 runs per command with randomized order (seed 42). Timing uses Python's `perf_counter_ns` around each subprocess, so process startup is included. The table records the pre-cache baseline; [raw timings](../benchmarks/results/ls_vs_auls.csv) are in milliseconds.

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
