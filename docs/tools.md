# Tool concepts

Utility names use the `au` prefix followed by the existing command name. `auexec` covers structured shell execution. `auls` and its [`auinit`](auinit.md) setup command are implemented; the other utilities are proposals. The [roadmap](roadmap.md) tracks status and priority.

| Existing | AU utility | Purpose |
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

## Implemented command

`auls --context project` reports supported language, framework and build facts, conventional directories, entrypoints, configuration, generated directories, Git state and evidence. It leaves `project.architecture` as `null`. The exact CLI arguments, output fields and detector limits are in [auls.md](auls.md).

## Proposed contracts

The following commands and outputs are design examples. They cannot be run from this repository.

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
