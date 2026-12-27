# `auls` implementation plan

Status: implementation plan, with an initial CLI now available. See [auls.md](auls.md) for implemented behavior and limitations. No agent-task benchmark results exist yet. This plan describes the first P0 utility in [tools.md](tools.md); it does not require the persistent workspace in [architecture.md](architecture.md).

## Goal and first release boundary

Make one local command answer two common agent questions: "What is directly in this directory?" and "What can I establish about this project from its files?" Return compact, structured facts with paths that an agent can inspect next. Every semantic label must have a deterministic source; unknown facts stay unknown.

The first release is a standalone, read-only CLI for Linux, macOS, and Windows, including WSL paths as seen inside WSL. It uses no model calls, daemon, index, network access, or file writes. CLI output is the integration surface; an MCP adapter can be added after the CLI contract stabilizes.

## Command and output contract

```text
auls [PATH] [--context project] [--format yaml|json|text] [--max-entries N]
```

- `PATH` is a directory, defaults to the current working directory, and is the scan boundary. Resolve it to an absolute path for filesystem operations. Do not silently climb to a parent repository or inspect sibling directories.
- With no context flag, list the direct children of `PATH`, sorted by path name. Include name, path relative to `PATH`, kind (`file`, `directory`, `symlink`, or `other`), and symlink target only when it can be read. Do not recurse.
- `--context project` returns a bounded project summary rooted at `PATH`, using the `project`, `directories`, `entrypoints`, `configuration`, `generated`, and `git` sections from the original proposal. Plain `auls` returns `entries` instead of those summary sections.
- YAML is the default, matching [tools.md](tools.md). `--format json` serializes the same fields for callers that prefer JSON; `--format text` is a compact human view. Standard output contains one document; diagnostics go to standard error. Use schema version `1` and deterministic key and list ordering.
- `--max-entries N` limits returned direct children and inspected nested paths. The default is 2,000; reject zero and values above 20,000. Report `truncated: true` and a warning when a limit is hit. Truncation must never be presented as complete discovery.
- Exit `0` for a successful scan, including an explicit partial result; `2` for invalid arguments or a nonexistent/non-directory path; `3` for an unreadable root; `4` for an internal failure. An unreadable child or unavailable Git command yields a warning and partial data rather than failing the whole command.

Proposed version 1 `auls --context project` output (illustrative, not observed):

```yaml
schema_version: 1
root: /work/example
project:
  language: Java 21
  framework: Spring Boot
  build: Maven
  architecture: null
directories:
  src/main/java: application source
  src/main/resources: configuration
  src/test/java: automated tests
entrypoints:
  - src/main/java/com/example/Application.java
configuration:
  - pom.xml
  - src/main/resources/application.yml
generated:
  - target/
git:
  state: available
  branch: development
  modified_files: 3
  untracked_files: 0
evidence:
  project:
    language: [pom.xml]
    framework: [pom.xml, src/main/java/com/example/Application.java]
    build: [pom.xml]
  directories:
    src/main/java: [src/main/java]
    src/main/resources: [src/main/resources]
    src/test/java: [src/test/java]
  entrypoints:
    src/main/java/com/example/Application.java: [src/main/java/com/example/Application.java]
  configuration:
    pom.xml: [pom.xml]
    src/main/resources/application.yml: [src/main/resources/application.yml]
  generated:
    target/: [target/]
complete: true
truncated: false
warnings: []
```

The `project` fields keep the proposed compact shape. `architecture` remains `null` in version 1 because the initial detectors cannot reliably prove a layered design; do not emit `layered` from directory names alone. For plain `auls`, emit `schema_version`, `root`, an `entries` list of `name`/`path`/`kind`, `complete`, `truncated`, and `warnings`. Do not emit empty project-summary sections in plain mode.

Set `complete: false` when requested data could not be inspected, including a budget hit, unreadable child, skipped name, invalid manifest, or unavailable Git probe. `truncated` means the entry budget was hit specifically. Use `null` for an unknown project fact, Git branch, or Git count; never turn unknown into zero. `git.state` is `available`, `not_repository`, or `unavailable`. Every finding path is relative to `root`, uses `/` as the YAML/JSON separator, and is unique. The `evidence` section maps each semantic finding to inspected paths; omit an evidence key for a `null` or absent finding. An absent optional collection is an empty map or list. Warnings are objects with `code`, `message`, and optional `path`. Start with `limit_reached`, `unreadable_child`, `invalid_manifest`, `unsupported_name`, `git_unavailable`, and `detached_head`; omit raw file contents and absolute paths outside the root from messages.

## Discovery rules

1. Read direct children with filesystem metadata. Keep the listed entry even when later inspection fails. Sort by normalized relative path; use a byte-stable tie break so output is reproducible. Hidden files are included because manifests and Git metadata are often hidden.
2. For project context, inspect root manifests and recognized conventional locations up to three directory levels below the root. The Java entrypoint detector may scan beneath `src/main/java` to a maximum depth of 12 levels. Count every inspected path against `--max-entries`. Cap manifest reads at 1 MiB and source reads at 256 KiB per file. Do not follow symlinks during discovery. Never descend into `.git`, dependency caches, or known generated directories (`target`, `build`, `dist`, `node_modules`, `.venv`). Mark generated directories only when they exist; their contents are not read.
3. Use a small registry of deterministic detectors. Initial coverage: `pom.xml` for Maven and explicitly declared Java version; Spring Boot when an active Spring Boot dependency or application annotation is present; `Cargo.toml` for Rust/Cargo; `package.json` for Node package metadata and declared scripts; `pyproject.toml` for Python packaging. Record the manifest or source path as evidence. If a manifest is malformed or too large to inspect safely, warn and leave affected fields unknown. A manifest alone must not imply a framework or entrypoint.
4. Recognize directory roles only from existing conventional paths: `src/main/java`, `src/main/resources`, `src/test/java`, `src`, `tests`, and `test`. If a path could have multiple roles, use a fixed precedence and document it in the detector. Avoid labels such as "service layer" inferred from folder names alone.
5. Identify entrypoints from explicit metadata first: existing files named by `package.json` `main`/`bin`, Python project scripts as declared module/symbol targets, and directly supported build metadata. A Java Spring Boot application class may be reported only when a syntax-aware, bounded source scan finds both a main method and the `SpringBootApplication` annotation in the same file. Comments and string literals are not evidence. Attach the manifest or source path as evidence. Skip ambiguous candidates; do not rank them by filename.
6. Recognize configuration from the manifests above plus existing conventional files such as `application.yml`, `application.yaml`, `application.properties`, and `.env.example`. Treat `.env` as a filename only: never read or expose its contents. Do not list secrets as configuration evidence by default.
7. Query Git without altering the repository. Only report Git state when `PATH` is the repository's working-tree root. Use Git's NUL-delimited porcelain status with `--untracked-files=all`: `modified_files` counts distinct tracked paths with staged or unstaged changes; `untracked_files` counts distinct untracked paths. Count a rename once by its destination path. Handle detached HEAD with a `null` branch plus a warning. A missing Git executable, bare repository, or command error is `unavailable`, with no invented counts. Set a short process timeout so Git cannot hang the scan.

The root manifest rules intentionally leave mixed or nested monorepos partly described. A later version can add explicit subproject selection without changing the meaning of this root-scoped result.

## Implementation sequence

### 1. Create the CLI skeleton and schema

Add a Rust workspace with one `auls` binary, using the proposed Rust/Clap direction in [architecture.md](architecture.md). Keep a small split: CLI argument parsing, filesystem scan, detector registry, Git probe, result schema, and rendering. Serialize one result structure to YAML or JSON; publish `schema/auls-v1.schema.json` to validate either format after parsing. Add `auls --help` and `auls --version`. Document the new source/test layout and test command in [AGENTS.md](AGENTS.md).

Deliverable: the command parses arguments, validates the path and limit, and emits schema version 1 with an empty project summary where appropriate.

### 2. Implement direct listing and bounded discovery

Read directory entries once per directory, sort, enforce the budget, and report partial results consistently. Keep symlink metadata separate from target metadata and do not traverse symlinks. Handle Unicode names without lossy conversion. For a name that the platform cannot encode as Unicode, omit that entry from structured output, emit `unsupported_name`, and mark the result partial. Use only root-relative paths in findings.

Deliverable: plain `auls` works on empty, ordinary, hidden-file, large, unreadable-child, and symlink-containing directories.

### 3. Add evidence-based project detectors

Implement one detector at a time, beginning with Maven/Java/Spring Boot because [research.md](research.md) proposes Java/Spring repositories for evaluation. Add Cargo, Node, and Python manifest detection; then directory, configuration, generated-path, and entrypoint rules. Use bounded reads and parsing for manifest facts. Each detector returns findings and warnings without printing. Deduplicate findings by category/name/path and sort them before rendering.

Deliverable: `--context project` yields only facts supported by existing files, including an empty field where evidence is absent.

### 4. Add Git probe and text renderer

Implement Git as an optional probe with a timeout and explicit unavailable states. Generate YAML, JSON, and text from the same result object, preserving evidence and warnings. Keep text concise enough to scan, without adding facts that structured output lacks.

Deliverable: YAML, JSON, and text agree on all findings, and Git failures do not hide filesystem results.

### 5. Integrate and document

Add a short command guide with installation, examples, schema fields, limits, exit codes, and detector coverage. Update [README.md](README.md) and [tools.md](tools.md) so proposals are clearly distinguished from implemented behavior. Do not add a daemon or MCP adapter to this milestone.

Deliverable: a new contributor can build, test, and run the tool from a clean checkout.

## Verification and release criteria

Use temporary fixture repositories, not assumptions about a developer's machine. Add focused Rust tests for argument and path errors, stable ordering, schema serialization, evidence paths, budget truncation, symlink loops, unreadable children, malformed and oversized manifests, each detector's positive and negative case, Git clean/dirty/detached/unavailable states, and YAML/JSON/text agreement. Gate platform-specific permission tests where the operating system cannot reproduce them.

Run the documented build and test commands on Linux and at least one of macOS or Windows; run a WSL smoke test if WSL is an intended first release target. Run `git diff --check` and inspect the CLI's actual sample output before updating examples. For latency, measure cold and warm runs on fixture projects of stated file counts and compare with `ls` plus the equivalent manual manifest/Git commands. Publish the machine, fixture, command, repetitions, and raw measurements; set no performance claim until measured.

The first release is done when:

- The documented binary installs and all required fixtures pass on the supported platforms.
- Default YAML and optional JSON validate against the version 1 schema, remain parseable on partial scans, and have stable ordering across repeated runs on an unchanged tree.
- Every language, framework, build, directory-role, and entrypoint finding includes an existing evidence path; negative fixtures produce no false framework or entrypoint claim.
- The scan stays within its root, does not traverse symlinks, respects the entry budget, and reports incomplete results clearly.
- Git absence, permission errors, malformed manifests, and limits produce the specified status or warnings without fabricated findings.
- The command performs no repository writes, model calls, or network requests.
