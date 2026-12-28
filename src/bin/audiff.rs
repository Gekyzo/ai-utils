use auls::{
    agent::{self, Format},
    value::{self, Value},
};
use clap::Parser;
use std::{
    io::Read,
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
    thread,
    time::{Duration, Instant},
};

/// Report Git source changes with exact diff evidence
#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Working tree to inspect
    #[arg(long, default_value = ".")]
    root: PathBuf,
    /// Commit to compare with the current index and working tree
    #[arg(long, default_value = "HEAD")]
    base: String,
    /// Include the bounded unified diff in structured output
    #[arg(long)]
    patch: bool,
    /// Semantic declaration summary (included by default)
    #[arg(long)]
    semantic: bool,
    #[arg(long, default_value = "json")]
    format: Format,
    /// Maximum bytes read from Git diff output
    #[arg(long, default_value_t = 2_097_152)]
    max_bytes: usize,
}

fn git(root: &Path, args: &[&str], max_bytes: usize) -> Result<String, String> {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("cannot run git: {e}"))?;
    let mut stdout = child.stdout.take().ok_or("Git output unavailable")?;
    let reader = thread::spawn(move || -> Result<Vec<u8>, String> {
        let mut bytes = Vec::new();
        let mut chunk = [0; 8192];
        let mut exceeded = false;
        loop {
            let count = stdout.read(&mut chunk).map_err(|e| e.to_string())?;
            if count == 0 {
                break;
            }
            if bytes.len() + count <= max_bytes {
                bytes.extend_from_slice(&chunk[..count]);
            } else {
                exceeded = true;
            }
        }
        if exceeded {
            Err(format!("Git output exceeds {max_bytes} bytes"))
        } else {
            Ok(bytes)
        }
    });
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < Duration::from_secs(10) => {
                thread::sleep(Duration::from_millis(1))
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader.join();
                return Err("Git command timed out".into());
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader.join();
                return Err(e.to_string());
            }
        }
    };
    let bytes = reader.join().map_err(|_| "Git reader failed")??;
    if !status.success() {
        return Err("Git command failed".into());
    }
    String::from_utf8(bytes).map_err(|_| "Git output is not UTF-8".into())
}

#[derive(Clone)]
struct Signature {
    text: String,
    line: usize,
    name: String,
}

fn signature(line: &str, number: usize) -> Option<Signature> {
    let trimmed = line.trim();
    if ["//", "#", "*", "/*"]
        .iter()
        .any(|prefix| trimmed.starts_with(prefix))
    {
        return None;
    }
    let words: Vec<_> = trimmed.split_whitespace().collect();
    let name = if let Some(position) = words.iter().position(|word| {
        [
            "fn",
            "def",
            "function",
            "class",
            "struct",
            "enum",
            "trait",
            "interface",
        ]
        .contains(word)
    }) {
        words
            .get(position + 1)?
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .next()
            .unwrap_or("")
    } else if trimmed.contains('(')
        && (trimmed.ends_with('{') || trimmed.ends_with(';'))
        && words.len() >= 2
        && !trimmed.contains('=')
        && ![
            "if", "for", "while", "switch", "catch", "return", "match", "new",
        ]
        .contains(&words[0])
    {
        trimmed
            .split('(')
            .next()?
            .split_whitespace()
            .last()
            .unwrap_or("")
    } else {
        return None;
    };
    if name.is_empty() {
        return None;
    }
    Some(Signature {
        text: trimmed.into(),
        line: number,
        name: name.into(),
    })
}

struct Change {
    path: String,
    status: &'static str,
    additions: usize,
    deletions: usize,
    old: Vec<Signature>,
    new: Vec<Signature>,
    binary: bool,
}
impl Change {
    fn new() -> Self {
        Self {
            path: String::new(),
            status: "modified",
            additions: 0,
            deletions: 0,
            old: Vec::new(),
            new: Vec::new(),
            binary: false,
        }
    }
    fn to_value(&self) -> Value {
        let mut declarations = Vec::new();
        let mut used = vec![false; self.new.len()];
        for old in &self.old {
            let match_index = self
                .new
                .iter()
                .enumerate()
                .find(|(i, new)| !used[*i] && new.name == old.name)
                .map(|(i, _)| i);
            if let Some(i) = match_index {
                used[i] = true;
                if old.text != self.new[i].text {
                    declarations.push(declaration_value("changed", Some(old), Some(&self.new[i])));
                }
            } else {
                declarations.push(declaration_value("removed", Some(old), None));
            }
        }
        for (i, new) in self.new.iter().enumerate() {
            if !used[i] {
                declarations.push(declaration_value("added", None, Some(new)));
            }
        }
        value::map([
            ("path", value::string(&self.path)),
            ("status", value::string(self.status)),
            ("additions", Value::Number(self.additions as u64)),
            ("deletions", Value::Number(self.deletions as u64)),
            ("binary", Value::Bool(self.binary)),
            ("declarations", Value::List(declarations)),
        ])
    }
}

fn declaration_value(kind: &str, before: Option<&Signature>, after: Option<&Signature>) -> Value {
    value::map([
        ("change", value::string(kind)),
        (
            "name",
            value::string(after.or(before).unwrap().name.clone()),
        ),
        ("before", value::optional(before.map(|s| s.text.clone()))),
        ("after", value::optional(after.map(|s| s.text.clone()))),
        (
            "old_line",
            before
                .map(|s| Value::Number(s.line as u64))
                .unwrap_or(Value::Null),
        ),
        (
            "new_line",
            after
                .map(|s| Value::Number(s.line as u64))
                .unwrap_or(Value::Null),
        ),
    ])
}

fn hunk_start(header: &str, marker: char) -> Option<usize> {
    let part = header
        .split_whitespace()
        .find(|part| part.starts_with(marker))?;
    part[1..].split(',').next()?.parse().ok()
}

fn parse(patch: &str) -> Vec<Change> {
    let mut changes = Vec::new();
    let mut current: Option<Change> = None;
    let mut old_line = 0;
    let mut new_line = 0;
    for line in patch.lines() {
        if line.starts_with("diff --git ") {
            if let Some(change) = current.take() {
                changes.push(change);
            }
            let mut change = Change::new();
            if let Some((_, path)) = line
                .strip_prefix("diff --git a/")
                .and_then(|rest| rest.rsplit_once(" b/"))
            {
                change.path = path.into();
            }
            current = Some(change);
            continue;
        }
        let Some(change) = current.as_mut() else {
            continue;
        };
        if let Some(path) = line.strip_prefix("+++ b/") {
            change.path = path.into();
        } else if let Some(path) = line.strip_prefix("--- a/") {
            if change.path.is_empty() {
                change.path = path.into();
            }
        } else if line.starts_with("new file mode ") {
            change.status = "added";
        } else if line.starts_with("deleted file mode ") {
            change.status = "deleted";
        } else if line.starts_with("rename from ") {
            change.status = "renamed";
        } else if let Some(path) = line.strip_prefix("rename to ") {
            change.path = path.into();
        } else if line.starts_with("Binary files ") || line.starts_with("GIT binary patch") {
            change.binary = true;
        } else if line.starts_with("@@ ") {
            old_line = hunk_start(line, '-').unwrap_or(0);
            new_line = hunk_start(line, '+').unwrap_or(0);
        } else if let Some(removed) = line.strip_prefix('-') {
            if old_line > 0 {
                change.deletions += 1;
                if let Some(sig) = signature(removed, old_line) {
                    change.old.push(sig);
                }
                old_line += 1;
            }
        } else if let Some(added) = line.strip_prefix('+') {
            if new_line > 0 {
                change.additions += 1;
                if let Some(sig) = signature(added, new_line) {
                    change.new.push(sig);
                }
                new_line += 1;
            }
        } else if line.starts_with(' ') {
            old_line += 1;
            new_line += 1;
        }
    }
    if let Some(change) = current {
        changes.push(change);
    }
    changes
}

fn run(args: Args) -> Result<(), String> {
    if args.max_bytes == 0 {
        return Err("--max-bytes must be greater than zero".into());
    }
    let root = args.root.canonicalize().map_err(|e| e.to_string())?;
    if !root.is_dir() {
        return Err(format!("{} is not a directory", root.display()));
    }
    let top = git(&root, &["rev-parse", "--show-toplevel"], 4096)?;
    let top = PathBuf::from(top.trim())
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let reference = format!("{}^{{commit}}", args.base);
    let base = git(
        &top,
        &["rev-parse", "--verify", "--end-of-options", &reference],
        4096,
    )?;
    let base = base.trim();
    let patch = git(
        &top,
        &[
            "-c",
            "core.quotePath=false",
            "diff",
            "--no-ext-diff",
            "--no-textconv",
            "--unified=0",
            base,
            "--",
        ],
        args.max_bytes,
    )?;
    let changes = parse(&patch);
    let mut text = String::new();
    for change in &changes {
        text.push_str(&format!(
            "{} {} (+{}, -{})\n",
            change.status, change.path, change.additions, change.deletions
        ));
    }
    let mut fields = vec![
        ("schema_version", Value::Number(1)),
        ("root", value::string(top.display().to_string())),
        ("base", value::string(base)),
        ("complete", Value::Bool(true)),
        (
            "scope",
            value::string("tracked files relative to base; staged and unstaged changes"),
        ),
        (
            "validation",
            value::map([
                ("build", value::string("not_run")),
                ("tests", value::string("not_run")),
            ]),
        ),
        (
            "files",
            Value::List(changes.iter().map(Change::to_value).collect()),
        ),
    ];
    if args.patch {
        fields.push(("patch", value::string(patch)));
    }
    agent::print(&value::map(fields), args.format, &text);
    Ok(())
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("audiff: {message}");
            ExitCode::from(2)
        }
    }
}
