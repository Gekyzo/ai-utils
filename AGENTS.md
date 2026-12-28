# Repository Guidelines

## Project Structure & Module Organization

This repository documents au and implements `auls`, `aucat`, `aufind`, and `audiff`. `README.md` introduces the thesis; `docs/tools.md` describes command contracts and concepts; the individual CLI guides document working behavior; `docs/roadmap.md` tracks priorities and status; `docs/architecture.md` covers planned middleware; `docs/research.md` records evidence and evaluation. Diagrams live in `docs/diagrams/`. `src/main.rs` handles `auls`, `src/bin/` holds the other CLIs, `src/lib.rs` scans and detects project facts, and `src/value.rs` parses and renders structured data. `schema/auls-v2.schema.json` describes `auls` output. Rust fixture tests live in `tests/`; `benchmarks/` contains scripts and results. The unprioritized utilities and `auexec` are proposals.

## Development and Validation

Build and test the Rust CLI with:

```bash
cargo build
cargo test
cargo run -- --context project
```

Review the documents locally and use these checks before submitting changes:

```bash
rg --files                   # List project files
rg 'auls|aucat|aufind|audiff' README.md docs/*.md   # Find command references
git diff --check          # Catch whitespace errors in tracked edits
git status --short        # Check changed and newly added files
```

Commands shown in the documents, such as `au project overview`, are design examples, not working project commands. `auls`, `aucat`, `aufind`, and `audiff` are runnable; see their CLI guides for supported arguments. Do not report proposed commands as tested functionality.

## Agent File Discovery

Use `auls PATH --format json` when listing a directory for project exploration, instead of `ls`. Start with `auls . --context project --format json` when project facts would help, then use plain `auls` to see the immediate children of a directory. Project mode does not include the plain listing. If `auls` is not installed, run `cargo run --quiet --bin auls -- PATH --format json` from the repository root. Check `complete`, `truncated`, and `warnings` before relying on a result. Use `rg --files` for recursive file discovery and `git status` for working-tree details; these have different purposes from a directory listing. See [the agent setup guide](docs/auls.md#agent-setup-and-output-use) for details.

## Writing Style & Naming Conventions

Use descriptive Markdown headings, short paragraphs, fenced code blocks with language labels, and relative links for repository files. Keep command names and terminology consistent across documents: for example, use `auls`, `aucat`, and `aufind` for the P0 utilities. Distinguish proposals, illustrative output, and measured results explicitly. Preserve the existing lowercase document filenames; use names that describe the subject for new documents.

## Testing Guidelines

Rust integration tests live in `tests/*.rs` and run with `cargo test` (`cargo test --offline` when dependencies are cached). For documentation changes, check links and examples manually, run `git diff --check`, and confirm that claims about benchmarks or implementation are supported. For code changes, add focused fixtures and run `cargo fmt --check` and the tests.

## Commits & Pull Requests

Use a short imperative commit subject that names the change, such as `Document MVP evaluation criteria`. In pull requests, summarize the changed documents, explain any new claims or design decisions, link relevant issues when available, and include validation performed. Include screenshots only when a visual artifact changes.
