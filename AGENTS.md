# Repository Guidelines

## Project Structure & Module Organization

This repository documents au and implements its first utility, `auls`. `README.md` introduces the thesis; `docs/tools.md` describes command concepts; `docs/auls.md` documents the working CLI; `docs/roadmap.md` tracks priorities and command status; `docs/architecture.md` covers planned middleware; `docs/research.md` records evidence and evaluation. Diagrams live in `docs/diagrams/`. `src/main.rs` parses CLI arguments, `src/lib.rs` scans and detects project facts, and `src/value.rs` parses and renders structured data. `schema/auls-v1.schema.json` describes output. `tests/auls.rs` contains fixture tests; `benchmarks/` contains the listing latency benchmark and results. The remaining utilities are proposals.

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
rg 'auls|aucat|aufind' README.md docs/*.md   # Find references to proposed MVP commands
git diff --check          # Catch whitespace errors in tracked edits
git status --short        # Check changed and newly added files
```

Commands shown in the documents, such as `au project overview`, are design examples, not working project commands. `auls` is runnable; see `docs/auls.md` for its supported arguments. Do not report proposed commands as tested functionality.

## Writing Style & Naming Conventions

Use descriptive Markdown headings, short paragraphs, fenced code blocks with language labels, and relative links for repository files. Keep command names and terminology consistent across documents: for example, use `auls`, `aucat`, and `aufind` for the P0 utilities. Distinguish proposals, illustrative output, and measured results explicitly. Preserve the existing lowercase document filenames; use names that describe the subject for new documents.

## Testing Guidelines

Rust integration tests live in `tests/*.rs` and run with `cargo test` (`cargo test --offline` when dependencies are cached). For documentation changes, check links and examples manually, run `git diff --check`, and confirm that claims about benchmarks or implementation are supported. For code changes, add focused fixtures and run `cargo fmt --check` and the tests.

## Commits & Pull Requests

Use a short imperative commit subject that names the change, such as `Document MVP evaluation criteria`. In pull requests, summarize the changed documents, explain any new claims or design decisions, link relevant issues when available, and include validation performed. Include screenshots only when a visual artifact changes.
