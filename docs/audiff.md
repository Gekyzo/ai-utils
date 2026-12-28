# `audiff` CLI

`audiff` compares a Git commit with tracked files in the current index and working tree. It reports file changes and declaration lines found in the diff. It makes no model or network calls and does not run builds or tests.

```bash
cargo run --bin audiff -- --root . --base HEAD --format json
cargo run --bin audiff -- --root . --patch --format json
```

In a working tree with a change to `src/lib.rs`, text output included:

```text
modified src/lib.rs (+1, -0)
```

JSON is the default. The `files` array includes `path`, `status`, added and deleted line counts, `binary`, and `declarations`. Each declaration entry gives `change` (`added`, `removed`, or `changed`), `name`, before and after text, and old and new one-based line numbers when available. `--patch` includes the bounded unified diff for direct checking. `validation.build` and `validation.tests` are always `not_run`.

`--base` defaults to `HEAD` and must resolve to a commit. The comparison includes staged and unstaged tracked changes, excludes untracked files, and covers the entire repository containing `--root`. By default Git output is capped at 2 MiB via `--max-bytes`; Git operations have a 10-second limit. Oversized output and Git errors fail with status 2. Declaration detection uses line heuristics for common type and function syntax; multiline signatures and nonstandard syntax may be missed. The command does not infer callers, runtime impact, API compatibility, or database effects. `--semantic` is accepted for the declaration summary, which is already included by default.

A local [command benchmark](command-benchmarks.md) measures change inspection on a fixed Git fixture.
