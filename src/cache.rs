//! Best-effort, versioned cache for filesystem scan results.

use crate::{
    Entry, Git, Project, Report, Scan,
    value::{self, Value},
};
#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const VERSION: u64 = 1;
const MAX_CACHE_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Hit,
    Miss,
    Disabled,
}

pub fn run(
    path: &Path,
    limit: usize,
    project: bool,
    enabled: bool,
) -> Result<(Report, Status), (u8, String)> {
    let scan = Scan::new(path, limit)?;
    if !enabled {
        return scan.run(project).map(|report| (report, Status::Disabled));
    }
    let root = scan.root.clone();
    let destination = cache_file(&root, limit, project);
    if let Some(destination) = &destination {
        if let Some(mut report) = load(destination, &root, limit, project) {
            if project {
                report.refresh_git();
            }
            return Ok((report, Status::Hit));
        }
    }
    let (report, dependencies) = scan.run_tracked(project)?;
    if report.complete {
        if let Some(destination) = destination {
            let _ = save(&destination, &report, &dependencies, limit, project);
        }
    }
    Ok((report, Status::Miss))
}

fn cache_file(root: &Path, limit: usize, project: bool) -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))?;
    // Stable FNV-1a key; the canonical root is also checked inside the cache file.
    let mut hash = 0xcbf29ce484222325u64;
    for byte in root.to_string_lossy().as_bytes() {
        hash = (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3);
    }
    Some(base.join("au").join(format!(
        "{hash:016x}-{limit}-{}.json",
        if project { "project" } else { "plain" }
    )))
}

fn fingerprint(path: &Path) -> String {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return "missing".into();
    };
    let kind = if meta.is_dir() {
        "d"
    } else if meta.is_file() {
        "f"
    } else if meta.file_type().is_symlink() {
        "l"
    } else {
        "o"
    };
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    #[cfg(unix)]
    let changed = {
        use std::os::unix::fs::MetadataExt;
        format!("{}:{}", meta.ctime(), meta.ctime_nsec())
    };
    #[cfg(not(unix))]
    let changed = String::new();
    format!("{kind}:{}:{modified}:{changed}", meta.len())
}

fn save(
    destination: &Path,
    report: &Report,
    dependencies: &BTreeSet<PathBuf>,
    limit: usize,
    project: bool,
) -> std::io::Result<()> {
    let root = &report.root;
    let deps = dependencies
        .iter()
        .filter(|rel| !project || rel.as_os_str() != ".git")
        .map(|rel| {
            Value::List(vec![
                value::string(rel.to_string_lossy()),
                value::string(fingerprint(&root.join(rel))),
            ])
        })
        .collect();
    let document = value::map([
        ("version", Value::Number(VERSION)),
        ("root", value::string(root.to_string_lossy())),
        ("limit", Value::Number(limit as u64)),
        ("project_mode", Value::Bool(project)),
        ("dependencies", Value::List(deps)),
        ("report", report.to_value()),
    ]);
    let body = value::json(&document);
    if body.len() as u64 > MAX_CACHE_BYTES {
        return Ok(());
    }
    fs::create_dir_all(destination.parent().unwrap())?;
    #[cfg(unix)]
    fs::set_permissions(
        destination.parent().unwrap(),
        fs::Permissions::from_mode(0o700),
    )?;
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let temporary = destination.with_extension(format!("{}.{}.tmp", std::process::id(), nonce));
    let result = (|| {
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);
        let mut file = options.open(&temporary)?;
        file.write_all(body.as_bytes())?;
        file.sync_all()?;
        fs::rename(&temporary, destination)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn load(destination: &Path, root: &Path, limit: usize, project: bool) -> Option<Report> {
    let file = fs::File::open(destination).ok()?;
    if file.metadata().ok()?.len() > MAX_CACHE_BYTES {
        return None;
    }
    let body = fs::read_to_string(destination).ok()?;
    let document = value::parse_json(&body).ok()?;
    if numeric(document.get("version")?)? != VERSION
        || document.get("root")?.as_str()? != root.to_str()?
        || numeric(document.get("limit")?)? != limit as u64
        || document.get("project_mode") != Some(&Value::Bool(project))
    {
        return None;
    }
    let deps = document.get("dependencies")?.as_list()?;
    if deps.is_empty() || deps.len() > 20_100 {
        return None;
    }
    for pair in deps {
        let [rel, expected] = pair.as_list()? else {
            return None;
        };
        let rel = rel.as_str()?;
        let path = Path::new(rel);
        if path.is_absolute()
            || path
                .components()
                .any(|c| !matches!(c, std::path::Component::Normal(_)))
                && !rel.is_empty()
        {
            return None;
        }
        if fingerprint(&root.join(path)) != expected.as_str()? {
            return None;
        }
    }
    let report = decode_report(document.get("report")?, root)?;
    if !report.complete || report.project.is_some() != project {
        return None;
    }
    Some(report)
}

fn strings(value: &Value) -> Option<BTreeSet<String>> {
    value
        .as_list()?
        .iter()
        .map(|v| Some(v.as_str()?.to_owned()))
        .collect()
}
fn string_map(value: &Value) -> Option<BTreeMap<String, String>> {
    let Value::Map(map) = value else { return None };
    map.iter()
        .map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned())))
        .collect()
}
fn optional(value: &Value) -> Option<Option<String>> {
    match value {
        Value::Null => Some(None),
        Value::String(s) => Some(Some(s.clone())),
        _ => None,
    }
}
fn number(value: &Value) -> Option<Option<u64>> {
    match value {
        Value::Null => Some(None),
        other => Some(Some(numeric(other)?)),
    }
}
fn numeric(value: &Value) -> Option<u64> {
    match value {
        Value::Number(n) => Some(*n),
        Value::String(s) => s.parse().ok(),
        _ => None,
    }
}
fn decode_report(value: &Value, root: &Path) -> Option<Report> {
    if value.get("root")?.as_str()? != root.to_str()? || numeric(value.get("schema_version")?)? != 2
    {
        return None;
    }
    let Value::Bool(complete) = value.get("complete")? else {
        return None;
    };
    let Value::Bool(truncated) = value.get("truncated")? else {
        return None;
    };
    if !complete || *truncated || !value.get("warnings")?.as_list()?.is_empty() {
        return None;
    }
    let mut report = Report {
        root: root.to_owned(),
        entries: Vec::new(),
        project: None,
        complete: true,
        truncated: false,
        warnings: Vec::new(),
    };
    if let Some(entries) = value.get("entries") {
        for item in entries.as_list()? {
            let kind = match item.get("kind")?.as_str()? {
                "file" => "file",
                "directory" => "directory",
                "symlink" => "symlink",
                "other" => "other",
                _ => return None,
            };
            report.entries.push(Entry {
                name: item.get("name")?.as_str()?.into(),
                path: item.get("path")?.as_str()?.into(),
                kind,
                target: match item.get("target") {
                    Some(v) => optional(v)?,
                    None => None,
                },
                description: match item.get("description") {
                    Some(v) => optional(v)?,
                    None => None,
                },
            });
        }
    } else {
        let info = value.get("project")?;
        let mut project = Project::new();
        project.language = optional(info.get("language")?)?;
        project.framework = optional(info.get("framework")?)?;
        project.build = optional(info.get("build")?)?;
        project.directories = string_map(value.get("directories")?)?;
        project.entrypoints = strings(value.get("entrypoints")?)?;
        project.configuration = strings(value.get("configuration")?)?;
        project.generated = strings(value.get("generated")?)?;
        let git = value.get("git")?;
        project.git = Git {
            state: match git.get("state")?.as_str()? {
                "available" => "available",
                "not_repository" => "not_repository",
                "unavailable" => "unavailable",
                _ => return None,
            },
            branch: optional(git.get("branch")?)?,
            modified: number(git.get("modified_files")?)?,
            untracked: number(git.get("untracked_files")?)?,
        };
        let Value::Map(groups) = value.get("evidence")? else {
            return None;
        };
        for (group, fields) in groups {
            let Value::Map(fields) = fields else {
                return None;
            };
            let mut decoded = BTreeMap::new();
            for (field, paths) in fields {
                decoded.insert(field.clone(), strings(paths)?);
            }
            project.evidence.insert(group.clone(), decoded);
        }
        report.project = Some(project);
    }
    Some(report)
}
