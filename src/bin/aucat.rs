use auls::{
    agent::{self, Format},
    value::{self, Value},
};
use clap::Parser;
use std::{path::PathBuf, process::ExitCode};

/// Read exact source ranges or a bounded structural outline
#[derive(Parser)]
#[command(version, about)]
struct Args {
    path: PathBuf,
    /// Return an outline (the default mode)
    #[arg(long, conflicts_with_all = ["lines", "symbol", "raw"])]
    outline: bool,
    /// Return an inclusive, one-based range: START:END
    #[arg(long, conflicts_with_all = ["symbol", "raw"])]
    lines: Option<String>,
    /// Return declarations with this exact name and their source text
    #[arg(long, conflicts_with = "raw")]
    symbol: Option<String>,
    /// Return the complete original file
    #[arg(long)]
    raw: bool,
    #[arg(long, default_value = "json")]
    format: Format,
    /// Maximum file size accepted for reading
    #[arg(long, default_value_t = 1_048_576)]
    max_bytes: u64,
}

#[derive(Clone)]
struct Item {
    kind: &'static str,
    name: String,
    signature: String,
    start: usize,
    end: usize,
}

fn identifier(text: &str) -> &str {
    text.trim_start_matches("r#")
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .next()
        .unwrap_or("")
}

fn declaration(line: &str) -> Option<(&'static str, String)> {
    let trimmed = line.trim();
    if trimmed.is_empty()
        || ["//", "#", "*", "/*", "--"]
            .iter()
            .any(|prefix| trimmed.starts_with(prefix))
        || trimmed.len() > 500
    {
        return None;
    }
    let tokens: Vec<_> = trimmed.split_whitespace().collect();
    for (index, token) in tokens.iter().enumerate() {
        let kind = match *token {
            "fn" | "def" | "function" => "function",
            "class" | "struct" | "enum" | "trait" | "interface" => "type",
            "impl" => "implementation",
            _ => continue,
        };
        let name = tokens.get(index + 1).map(|s| identifier(s)).unwrap_or("");
        if !name.is_empty() {
            return Some((kind, name.into()));
        }
    }
    // Java and C-style methods, excluding control statements and calls.
    if trimmed.contains('(') && (trimmed.contains('{') || trimmed.ends_with(';')) {
        let before = trimmed.split('(').next()?.trim();
        let name = before.split_whitespace().last().map(identifier)?;
        let excluded = ["if", "for", "while", "switch", "catch", "return", "new"];
        let first = before.split_whitespace().next().unwrap_or("");
        if !name.is_empty()
            && !excluded.contains(&name)
            && ![
                "if", "for", "while", "switch", "catch", "return", "match", "let", "new",
            ]
            .contains(&first)
            && before.split_whitespace().count() >= 2
            && !before.contains('=')
        {
            return Some(("method", name.into()));
        }
    }
    None
}

fn block_end(lines: &[&str], start: usize) -> usize {
    let line = lines[start - 1];
    if line.trim_end().ends_with(':') && !line.contains('{') {
        let indent = line.chars().take_while(|c| *c == ' ' || *c == '\t').count();
        let mut end = start;
        for (index, next) in lines.iter().enumerate().skip(start) {
            if next.trim().is_empty() || next.trim_start().starts_with('#') {
                continue;
            }
            let next_indent = next.chars().take_while(|c| *c == ' ' || *c == '\t').count();
            if next_indent <= indent {
                break;
            }
            end = index + 1;
        }
        return end;
    }
    let mut depth = 0i64;
    let mut opened = false;
    for (index, next) in lines.iter().enumerate().skip(start - 1) {
        for c in next.chars() {
            if c == '{' {
                depth += 1;
                opened = true;
            } else if c == '}' && opened {
                depth -= 1;
            }
        }
        if opened && depth <= 0 {
            return index + 1;
        }
        if !opened && index > start + 2 {
            break;
        }
    }
    start
}

fn outline(lines: &[&str]) -> Vec<Item> {
    lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| {
            let (kind, name) = declaration(line)?;
            let start = index + 1;
            Some(Item {
                kind,
                name,
                signature: line.trim().to_owned(),
                start,
                end: block_end(lines, start),
            })
        })
        .collect()
}

fn item_value(item: &Item, content: Option<String>) -> Value {
    let mut fields = vec![
        ("kind", value::string(item.kind)),
        ("name", value::string(&item.name)),
        ("signature", value::string(&item.signature)),
        ("start_line", Value::Number(item.start as u64)),
        ("end_line", Value::Number(item.end as u64)),
    ];
    if let Some(content) = content {
        fields.push(("content", value::string(content)));
    }
    value::map(fields)
}

fn run(args: Args) -> Result<(), String> {
    let path = args.path.canonicalize().map_err(|e| e.to_string())?;
    let source = agent::read_text(&path, args.max_bytes)?;
    let lines = agent::lines(&source);
    let mode = if args.raw {
        "raw"
    } else if args.lines.is_some() {
        "lines"
    } else if args.symbol.is_some() {
        "symbol"
    } else {
        "outline"
    };
    let mut text = String::new();
    let mut fields = vec![
        ("schema_version", Value::Number(1)),
        ("path", value::string(path.display().to_string())),
        ("mode", value::string(mode)),
        ("complete", Value::Bool(true)),
        ("total_lines", Value::Number(lines.len() as u64)),
    ];
    match mode {
        "raw" => {
            fields.push(("content", value::string(&source)));
            text = source;
        }
        "lines" => {
            let input = args.lines.unwrap();
            let (start, end) = input.split_once(':').ok_or("--lines expects START:END")?;
            let start: usize = start.parse().map_err(|_| "invalid start line")?;
            let end: usize = end.parse().map_err(|_| "invalid end line")?;
            if start == 0 || end < start || end > lines.len() {
                return Err(format!("range must be within 1..={}", lines.len()));
            }
            let content = agent::range(&lines, start, end);
            fields.extend([
                ("start_line", Value::Number(start as u64)),
                ("end_line", Value::Number(end as u64)),
                ("content", value::string(&content)),
            ]);
            text = content;
        }
        "symbol" | "outline" => {
            let items: Vec<_> = outline(&lines)
                .into_iter()
                .filter(|item| args.symbol.as_ref().is_none_or(|name| name == &item.name))
                .collect();
            if mode == "symbol" && items.is_empty() {
                return Err(format!(
                    "symbol '{}' not found in outline",
                    args.symbol.unwrap()
                ));
            }
            for item in &items {
                text.push_str(&format!(
                    "{} {} [{}-{}]\n",
                    item.kind, item.name, item.start, item.end
                ));
                if mode == "symbol" {
                    text.push_str(&agent::range(&lines, item.start, item.end));
                }
            }
            fields.push((
                "items",
                Value::List(
                    items
                        .iter()
                        .map(|item| {
                            item_value(
                                item,
                                (mode == "symbol")
                                    .then(|| agent::range(&lines, item.start, item.end)),
                            )
                        })
                        .collect(),
                ),
            ));
        }
        _ => unreachable!(),
    }
    agent::print(&value::map(fields), args.format, &text);
    Ok(())
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("aucat: {message}");
            ExitCode::from(2)
        }
    }
}
