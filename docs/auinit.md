# `auinit` CLI

`auinit` creates the optional `.auls.toml` file for a directory. It makes no model or network calls. It prints instructions and a prompt that you can give to an LLM to draft short descriptions of the directory's immediate children.

```bash
cargo run --bin auinit -- .
```

After `cargo install --path .`, run:

```text
auinit [PATH]
```

`PATH` defaults to the current directory. The command creates a zero byte `.auls.toml` there. An empty file is valid for [`auls`](auls.md) and supplies no descriptions. On a later run, `auinit` leaves an existing regular file untouched and prints the prompt again. If `.auls.toml` names a directory or another non-file entry, the command reports an error.

Fill the file with a `[descriptions]` TOML table. Each key is the name of a direct child, and each value is a short, single-line description of 1–240 characters. Quote keys containing punctuation. For example:

```toml
[descriptions]
src = "Application source code"
"Cargo.toml" = "Rust package manifest"
```

The printed LLM prompt asks for evidence-based descriptions and valid TOML. Review the generated text before placing it in `.auls.toml`; `auinit` does not write generated descriptions.

Exit status `0` means the file was created or already exists as a regular file. Status `2` means the path is invalid or `.auls.toml` is not a regular file. Status `3` means file creation failed.
