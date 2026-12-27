# Proposed tools

Utility names use the `au` prefix followed by the existing command name. `auexec` covers structured shell execution.

| Existing | Proposed | Purpose |
|---|---|---|
| ls | auls | Context-aware directory listing |
| cat | aucat | Structured selective reading |
| find | aufind | Semantic discovery |
| grep | augrep | Symbol and semantic search |
| tree | autree | Architectural mapping |
| sed | aused | Structure-aware editing |
| diff | audiff | Semantic change analysis |
| ps | aups | Process relationships |
| tail | autail | Log aggregation |
| man | auman | Machine-readable documentation |
| du | audu | Storage analysis |
| env | auenv | Safe environment discovery |
| git | augit | Repository state |
| make | aumake | Build diagnostics |
| shell execution | auexec | Structured execution feedback |

## Illustrative contracts

`auls --context project` returns detected language, framework, build system, directories, entrypoints, configuration, generated files and Git state. Architecture labels should be evidence-based.

The implemented CLI and its actual fields are documented in [auls.md](auls.md). The YAML below is an earlier illustrative output sketch. The CLI defaults to YAML and also supports JSON and text output.

```yaml
project:
  language: Java 21
  framework: Spring Boot
  build: Maven
directories:
  src/main/java: application source
  src/main/resources: configuration
  src/test/java: automated tests
entrypoints: [Application.java]
configuration: [pom.xml, application.yml]
generated: [target/]
git:
  branch: development
  modified_files: 3
```

`aucat ClassificationService.java --outline` returns class annotations, dependencies and method signatures with source ranges, rather than an entire 600-line file.

```yaml
class: ClassificationService
annotations: [Service, Transactional]
dependencies: [ClassificationRepository, KafkaTemplate, DocumentTypeRepository]
methods:
  - 'create(request): Classification [42-89]'
  - 'findById(id): Classification [91-105]'
  - 'cancel(id): void [107-145]'
  - 'process(id): void [147-320]'
  - 'publishEvent(event): void [322-350]'
```

`aucat ClassificationService.java --symbol cancel` retrieves the exact relevant method.

`aufind "Where are incoming requests authenticated?"` returns ranked source locations and relationships, e.g. SecurityConfig -> JwtAuthenticationFilter -> TokenService. Intent search may require optional embeddings or query expansion.

`audiff --semantic` returns signature changes, affected callers, database schema changes, API contract changes and validation results. Compilation and test results must be based on actual execution; uncertain impacts must be labeled.

## Optimization objectives
Token consumption, context relevance, semantic understanding, tool-call latency, autonomous decisions, reliability, capability discoverability and verification. Optimize useful information per token, not just CPU or memory. Preserve exact-source access to avoid lossy compression.
