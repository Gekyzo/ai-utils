# `aucat` CLI

`aucat` reads one UTF-8 file and returns a compact declaration outline or literal source text. It makes no model or network calls and does not change the file.

```bash
cargo run --bin aucat -- src/agent.rs --outline
cargo run --bin aucat -- src/agent.rs --symbol read_text
cargo run --bin aucat -- src/agent.rs --lines 1:2 --format text
cargo run --bin aucat -- src/agent.rs --raw
```

The last range command produced:

```text
//! Shared, bounded output helpers for the discovery commands.

```

`--outline` is the default. It lists `kind`, `name`, `signature`, `start_line`, and `end_line` for declarations detected in Rust, Python, Java, and similar syntax. `--symbol NAME` selects exact name matches from that outline and adds literal `content`. `--lines START:END` uses inclusive, one-based line numbers and returns the original bytes decoded as UTF-8 in `content`. `--raw` returns the complete text. The modes are mutually exclusive. JSON is the default; `--format yaml` and `--format text` are also available.

Structured output includes `schema_version: 1`, the canonical `path`, `mode`, `complete`, and `total_lines`. The default `--max-bytes` is 1 MiB; larger files, non-UTF-8 files, missing symbols, and invalid ranges fail with exit status 2. Syntax detection is heuristic. String literals, comments, unusual syntax, and braces inside strings may cause inaccurate outlines or symbol boundaries. Use `--lines` or `--raw` when an exact source span matters.

A local [command benchmark](command-benchmarks.md) includes outline and exact-range readings on a fixed fixture.
