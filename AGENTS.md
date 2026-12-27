# Repository Guidelines

## Project Structure & Module Organization

This repository is currently a documentation and research project for au, a proposed set of AI-native computer interfaces. `README.md` introduces the thesis and links to the other documents. `tools.md` describes proposed commands and output contracts; `architecture.md` covers the planned middleware and persistent workspace; `research.md` records evidence, experiments, and the roadmap. There are no source, test, or asset directories yet. If implementation begins, document the new layout here and keep examples aligned with actual behavior.

## Development and Validation

There is no build system or runnable application at present. Review the documents locally and use these checks before submitting changes:

```bash
rg --files                   # List project files
rg 'auls|aucat|aufind' *.md   # Find references to proposed MVP commands
git diff --check          # Catch whitespace errors in tracked edits
git status --short        # Check changed and newly added files
```

Commands shown in the documents, such as `au project overview`, are design examples, not working project commands. Do not report them as tested functionality.

## Writing Style & Naming Conventions

Use descriptive Markdown headings, short paragraphs, fenced code blocks with language labels, and relative links for repository files. Keep command names and terminology consistent across documents: for example, use `auls`, `aucat`, and `aufind` for the P0 utilities. Distinguish proposals, illustrative output, and measured results explicitly. Preserve the existing lowercase document filenames; use names that describe the subject for new documents.

## Testing Guidelines

No testing framework or coverage target exists yet. For documentation changes, check links and examples manually, run `git diff --check`, and confirm that claims about benchmarks or implementation are supported. When code is added, include focused tests and document the test command and naming convention in this guide.

## Commits & Pull Requests

The repository has no commits yet, so it has no established commit-message convention. Use a short imperative subject that names the change, such as `Document MVP evaluation criteria`. In pull requests, summarize the changed documents, explain any new claims or design decisions, link relevant issues when available, and include validation performed. Include screenshots only when a visual artifact changes.
