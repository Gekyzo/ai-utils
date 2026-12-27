# `auinit` CLI

`auinit` creates the optional shared `.au.toml` configuration file for a directory. It makes no model or network calls. It prints instructions and a prompt that you can give to an LLM to draft short descriptions of the directory's immediate children. It also primes the plain `auls` scan cache when the scan completes successfully.

```bash
cargo run --bin auinit -- .
```

After `cargo install --path .`, run:

```text
auinit [PATH]
```

`PATH` defaults to the current directory. The command creates a zero byte `.au.toml` there. An empty file is valid for [`auls`](auls.md) and supplies no descriptions. On a later run, `auinit` leaves an existing regular file untouched and prints the prompt again. If `.au.toml` names a directory or another non-file entry, the command reports an error. Cache priming is best effort; a cache failure does not fail initialization.

Fill the file with a `[descriptions]` TOML table. Each key is the name of a direct child, and each value is a short, single-line description of 1–240 characters. Quote keys containing punctuation. For example:

```toml
[descriptions]
src = "Application source code"
"Cargo.toml" = "Rust package manifest"
```

The printed LLM prompt asks for evidence-based descriptions and valid TOML. Review the generated text before adding its `[descriptions]` table to `.au.toml`, preserving any other sections. `auinit` does not write generated descriptions.

Exit status `0` means the file was created or already exists as a regular file. Status `2` means the path is invalid or `.au.toml` is not a regular file. Status `3` means file creation failed.
