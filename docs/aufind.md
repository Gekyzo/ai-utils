# `aufind` CLI

`aufind` searches a project tree for filenames, paths, and text matching query terms. It makes no model or network calls. Results are ranked lexical matches with evidence, not semantic answers.

```bash
cargo run --bin aufind -- "read_text" --root src --max-results 2 --format text
```

On this repository, that command produced:

```text
agent.rs (score 3):23
bin/aucat.rs (score 3):164
```

JSON is the default. Each result includes a relative `path`, `score`, `evidence` explaining matching terms, and a one-based `line` and short `excerpt` if a text match was found. Filename matches add 12 points, path matches add 6, and the first matching content line adds 3 per term. Scores rank candidates within one run; they are not probabilities. Common generated directories such as `.git`, `target`, and `node_modules` and all symlinks are skipped.

The default bounds are 20 results, 4,000 files, depth 12, and 64 KiB read per file. Use `--max-results`, `--max-files`, `--max-depth`, and `--max-read-bytes` to change them. `complete`, `truncated`, `warnings`, `files_inspected`, and `content_skipped` describe the scan. A result cap or scan cap sets `truncated`; unreadable, oversized, or non-UTF-8 content increments `content_skipped` and makes `complete` false. Paths can still match when content is skipped. Search does not use a language parser, embeddings, or an index. Exit status 2 indicates an invalid query, root, or limit.

A local [command benchmark](command-benchmarks.md) measures a bounded search on a fixed fixture.
