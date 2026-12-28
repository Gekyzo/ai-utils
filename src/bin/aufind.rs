use auls::{
    agent::{self, Format},
    value::{self, Value},
};
use clap::Parser;
use std::{
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

/// Rank source locations using verified path and text matches
#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Words or a phrase to locate
    query: String,
    /// Project directory
    #[arg(long, default_value = ".")]
    root: PathBuf,
    #[arg(long, default_value = "json")]
    format: Format,
    #[arg(long, default_value_t = 20)]
    max_results: usize,
    #[arg(long, default_value_t = 4000)]
    max_files: usize,
    #[arg(long, default_value_t = 12)]
    max_depth: usize,
    #[arg(long, default_value_t = 65_536)]
    max_read_bytes: u64,
}

struct Hit {
    path: String,
    score: usize,
    evidence: Vec<String>,
    line: Option<usize>,
    excerpt: Option<String>,
}

fn terms(query: &str) -> Vec<String> {
    const STOP: &[&str] = &[
        "a", "an", "and", "are", "at", "by", "for", "from", "in", "is", "of", "on", "or", "the",
        "to", "where", "which", "with",
    ];
    let mut result: Vec<String> = query
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .map(str::to_ascii_lowercase)
        .filter(|s| s.len() > 1 && !STOP.contains(&s.as_str()))
        .collect();
    result.sort();
    result.dedup();
    result
}

fn matches(haystack: &str, term: &str) -> bool {
    haystack.contains(term)
        || (term.len() >= 5
            && haystack.contains(term.trim_end_matches("ing").trim_end_matches("ed")))
}

fn inspect(root: &Path, path: &Path, query: &[String], max_bytes: u64) -> (Option<Hit>, bool) {
    let relative = path
        .strip_prefix(root)
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/");
    let lower = relative.to_ascii_lowercase();
    let filename = path
        .file_name()
        .unwrap()
        .to_string_lossy()
        .to_ascii_lowercase();
    let mut score = 0usize;
    let mut evidence = Vec::new();
    for term in query {
        if matches(&filename, term) {
            score += 12;
            evidence.push(format!("filename matches '{term}'"));
        } else if matches(&lower, term) {
            score += 6;
            evidence.push(format!("path matches '{term}'"));
        }
    }
    let mut line = None;
    let mut excerpt = None;
    let source = agent::read_text(path, max_bytes);
    let skipped_content = source.is_err();
    if let Ok(source) = source {
        for (index, text) in source.lines().enumerate() {
            let lower = text.to_ascii_lowercase();
            let count = query.iter().filter(|term| matches(&lower, term)).count();
            if count > 0 {
                let new_score = count * 3;
                if line.is_none() {
                    line = Some(index + 1);
                    excerpt = Some(text.trim().chars().take(200).collect());
                }
                score += new_score;
                evidence.push(format!(
                    "line {} matches {} query term(s)",
                    index + 1,
                    count
                ));
                break;
            }
        }
    }
    (
        (score > 0).then_some(Hit {
            path: relative,
            score,
            evidence,
            line,
            excerpt,
        }),
        skipped_content,
    )
}

fn walk(
    root: &Path,
    dir: &Path,
    depth: usize,
    args: &Args,
    query: &[String],
    hits: &mut Vec<Hit>,
    files: &mut usize,
    content_skipped: &mut usize,
    truncated: &mut bool,
    warnings: &mut Vec<String>,
) {
    if depth > args.max_depth {
        *truncated = true;
        return;
    }
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => {
            warnings.push(format!("{}: {e}", dir.display()));
            return;
        }
    };
    let mut entries: Vec<_> = entries
        .filter_map(|entry| match entry {
            Ok(entry) => Some(entry),
            Err(e) => {
                warnings.push(format!("{}: {e}", dir.display()));
                None
            }
        })
        .collect();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let name = entry.file_name();
        if [
            ".git",
            "target",
            "node_modules",
            ".venv",
            "venv",
            "__pycache__",
            "dist",
            "build",
        ]
        .iter()
        .any(|skip| name == *skip)
        {
            continue;
        }
        let path = entry.path();
        let kind = match entry.file_type() {
            Ok(kind) => kind,
            Err(e) => {
                warnings.push(format!("{}: {e}", path.display()));
                continue;
            }
        };
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            walk(
                root,
                &path,
                depth + 1,
                args,
                query,
                hits,
                files,
                content_skipped,
                truncated,
                warnings,
            );
        } else if kind.is_file() {
            if *files >= args.max_files {
                *truncated = true;
                return;
            }
            *files += 1;
            let (hit, skipped) = inspect(root, &path, query, args.max_read_bytes);
            if skipped {
                *content_skipped += 1;
            }
            if let Some(hit) = hit {
                hits.push(hit);
            }
        }
        if *truncated && *files >= args.max_files {
            return;
        }
    }
}

fn run(args: Args) -> Result<(), String> {
    if args.max_results == 0 || args.max_files == 0 || args.max_read_bytes == 0 {
        return Err("limits must be greater than zero".into());
    }
    let query = terms(&args.query);
    if query.is_empty() {
        return Err("query has no searchable terms".into());
    }
    let root = args.root.canonicalize().map_err(|e| e.to_string())?;
    if !root.is_dir() {
        return Err(format!("{} is not a directory", root.display()));
    }
    let mut hits = Vec::new();
    let mut files = 0;
    let mut content_skipped = 0;
    let mut truncated = false;
    let mut warnings = Vec::new();
    walk(
        &root,
        &root,
        0,
        &args,
        &query,
        &mut hits,
        &mut files,
        &mut content_skipped,
        &mut truncated,
        &mut warnings,
    );
    hits.sort_by(|a, b| b.score.cmp(&a.score).then(a.path.cmp(&b.path)));
    if hits.len() > args.max_results {
        truncated = true;
        hits.truncate(args.max_results);
    }
    let mut display = String::new();
    let results = hits
        .iter()
        .map(|hit| {
            display.push_str(&format!("{} (score {})", hit.path, hit.score));
            if let Some(line) = hit.line {
                display.push_str(&format!(":{line}"));
            }
            display.push('\n');
            value::map([
                ("path", value::string(&hit.path)),
                ("score", Value::Number(hit.score as u64)),
                ("evidence", value::strings(hit.evidence.clone())),
                (
                    "line",
                    hit.line
                        .map(|n| Value::Number(n as u64))
                        .unwrap_or(Value::Null),
                ),
                ("excerpt", value::optional(hit.excerpt.clone())),
            ])
        })
        .collect();
    let result = value::map([
        ("schema_version", Value::Number(1)),
        ("root", value::string(root.display().to_string())),
        ("query", value::string(args.query)),
        ("terms", value::strings(query)),
        ("files_inspected", Value::Number(files as u64)),
        ("content_skipped", Value::Number(content_skipped as u64)),
        (
            "complete",
            Value::Bool(!truncated && warnings.is_empty() && content_skipped == 0),
        ),
        ("truncated", Value::Bool(truncated)),
        ("warnings", value::strings(warnings)),
        ("results", Value::List(results)),
    ]);
    agent::print(&result, args.format, &display);
    Ok(())
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("aufind: {message}");
            ExitCode::from(2)
        }
    }
}
