//! Shared, bounded output helpers for the discovery commands.

use clap::ValueEnum;
use std::{fs, path::Path};

use crate::value::{self, Value};

#[derive(Clone, Copy, ValueEnum)]
pub enum Format {
    Json,
    Yaml,
    Text,
}

pub fn print(value: &Value, format: Format, text: &str) {
    match format {
        Format::Json => println!("{}", value::json(value)),
        Format::Yaml => print!("{}", value::yaml(value)),
        Format::Text => print!("{text}"),
    }
}

pub fn read_text(path: &Path, max_bytes: u64) -> Result<String, String> {
    let metadata = fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !metadata.is_file() {
        return Err(format!("{} is not a regular file", path.display()));
    }
    if metadata.len() > max_bytes {
        return Err(format!(
            "{} exceeds the {max_bytes} byte limit",
            path.display()
        ));
    }
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.len() as u64 > max_bytes {
        return Err(format!(
            "{} exceeds the {max_bytes} byte limit",
            path.display()
        ));
    }
    String::from_utf8(bytes).map_err(|_| format!("{} is not UTF-8 text", path.display()))
}

pub fn lines(text: &str) -> Vec<&str> {
    text.split_inclusive('\n').collect()
}

pub fn range(lines: &[&str], start: usize, end: usize) -> String {
    lines[start - 1..end].concat()
}
