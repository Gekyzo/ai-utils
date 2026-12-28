pub mod agent;
pub mod cache;
mod color;
pub mod value;

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, Metadata};
use std::io::Read;
use std::path::{Path, PathBuf};

use value::{Value, map, optional, string, strings};

#[derive(Clone, Debug)]
pub struct Warning {
    pub code: &'static str,
    pub message: String,
    pub path: Option<String>,
}
#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub path: String,
    pub kind: &'static str,
    pub target: Option<String>,
    pub description: Option<String>,
}
#[derive(Clone, Debug)]
pub struct Git {
    pub state: &'static str,
    pub branch: Option<String>,
    pub modified: Option<u64>,
    pub untracked: Option<u64>,
}
#[derive(Clone, Debug)]
pub struct Project {
    pub language: Option<String>,
    pub framework: Option<String>,
    pub build: Option<String>,
    pub directories: BTreeMap<String, String>,
    pub entrypoints: BTreeSet<String>,
    pub configuration: BTreeSet<String>,
    pub generated: BTreeSet<String>,
    pub git: Git,
    pub evidence: BTreeMap<String, BTreeMap<String, BTreeSet<String>>>,
    ambiguous: BTreeSet<String>,
}
impl Project {
    fn new() -> Self {
        Self {
            language: None,
            framework: None,
            build: None,
            directories: BTreeMap::new(),
            entrypoints: BTreeSet::new(),
            configuration: BTreeSet::new(),
            generated: BTreeSet::new(),
            git: Git {
                state: "not_repository",
                branch: None,
                modified: None,
                untracked: None,
            },
            evidence: BTreeMap::new(),
            ambiguous: BTreeSet::new(),
        }
    }
    fn fact(&mut self, field: &str, value: &str, evidence: &str) {
        if self.ambiguous.contains(field) {
            return;
        }
        let current = match field {
            "language" => &mut self.language,
            "framework" => &mut self.framework,
            _ => &mut self.build,
        };
        if current.as_deref().is_none_or(|v| v == value) {
            *current = Some(value.to_string());
            self.ev("project", field, evidence);
        } else {
            *current = None;
            self.ambiguous.insert(field.into());
            self.evidence
                .entry("project".into())
                .or_default()
                .remove(field);
        }
    }
    fn ev(&mut self, group: &str, key: &str, path: &str) {
        self.evidence
            .entry(group.into())
            .or_default()
            .entry(key.into())
            .or_default()
            .insert(path.into());
    }
    fn list(&mut self, group: &str, path: &str) {
        match group {
            "entrypoints" => {
                self.entrypoints.insert(path.into());
            }
            "configuration" => {
                self.configuration.insert(path.into());
            }
            "generated" => {
                self.generated.insert(path.into());
            }
            _ => {}
        }
        self.ev(group, path, path);
    }
}
#[derive(Clone, Debug)]
pub struct Report {
    pub root: PathBuf,
    pub entries: Vec<Entry>,
    pub project: Option<Project>,
    pub complete: bool,
    pub truncated: bool,
    pub warnings: Vec<Warning>,
}
impl Report {
    fn refresh_git(&mut self) {
        if self.project.is_none() {
            return;
        }
        let git = git::probe(&self.root, |code, message| {
            self.complete = false;
            self.warnings.push(Warning {
                code,
                message,
                path: None,
            });
        });
        self.project.as_mut().unwrap().git = git;
        self.warnings
            .sort_by(|a, b| (&a.code, &a.path, &a.message).cmp(&(&b.code, &b.path, &b.message)));
    }
    pub fn to_value(&self) -> Value {
        let mut common = BTreeMap::new();
        common.insert("schema_version".into(), Value::Number(2));
        common.insert(
            "root".into(),
            string(self.root.to_string_lossy().to_string()),
        );
        common.insert("complete".into(), Value::Bool(self.complete));
        common.insert("truncated".into(), Value::Bool(self.truncated));
        common.insert(
            "warnings".into(),
            Value::List(
                self.warnings
                    .iter()
                    .map(|w| {
                        let mut m = BTreeMap::from([
                            ("code".into(), string(w.code)),
                            ("message".into(), string(&w.message)),
                        ]);
                        if let Some(path) = &w.path {
                            m.insert("path".into(), string(path));
                        }
                        Value::Map(m)
                    })
                    .collect(),
            ),
        );
        if let Some(p) = &self.project {
            common.insert(
                "project".into(),
                map([
                    ("language", optional(p.language.clone())),
                    ("framework", optional(p.framework.clone())),
                    ("build", optional(p.build.clone())),
                    ("architecture", Value::Null),
                ]),
            );
            common.insert(
                "directories".into(),
                Value::Map(
                    p.directories
                        .iter()
                        .map(|(k, v)| (k.clone(), string(v)))
                        .collect(),
                ),
            );
            common.insert("entrypoints".into(), strings(p.entrypoints.iter().cloned()));
            common.insert(
                "configuration".into(),
                strings(p.configuration.iter().cloned()),
            );
            common.insert("generated".into(), strings(p.generated.iter().cloned()));
            common.insert(
                "git".into(),
                map([
                    ("state", string(p.git.state)),
                    ("branch", optional(p.git.branch.clone())),
                    (
                        "modified_files",
                        p.git.modified.map(Value::Number).unwrap_or(Value::Null),
                    ),
                    (
                        "untracked_files",
                        p.git.untracked.map(Value::Number).unwrap_or(Value::Null),
                    ),
                ]),
            );
            common.insert(
                "evidence".into(),
                Value::Map(
                    p.evidence
                        .iter()
                        .map(|(group, fields)| {
                            (
                                group.clone(),
                                Value::Map(
                                    fields
                                        .iter()
                                        .map(|(field, paths)| {
                                            (field.clone(), strings(paths.iter().cloned()))
                                        })
                                        .collect(),
                                ),
                            )
                        })
                        .collect(),
                ),
            );
        } else {
            common.insert(
                "entries".into(),
                Value::List(
                    self.entries
                        .iter()
                        .map(|e| {
                            let mut fields = vec![
                                ("name".into(), string(&e.name)),
                                ("path".into(), string(&e.path)),
                                ("kind".into(), string(e.kind)),
                            ];
                            if let Some(description) = &e.description {
                                fields.push(("description".into(), string(description)));
                            }
                            if let Some(target) = &e.target {
                                fields.push(("target".into(), string(target)));
                            }
                            Value::OrderedMap(fields)
                        })
                        .collect(),
                ),
            );
        }
        let mut ordered = Vec::new();
        for key in [
            "root",
            "complete",
            "truncated",
            "warnings",
            "schema_version",
        ] {
            ordered.push((key.into(), common.remove(key).unwrap()));
        }
        if let Some(entries) = common.remove("entries") {
            ordered.extend(common);
            ordered.push(("entries".into(), entries));
        } else {
            ordered.extend(common);
        }
        Value::OrderedMap(ordered)
    }
    pub fn text(&self) -> String {
        self.text_with_kind_color(false)
    }
    pub fn text_with_kind_color(&self, color_kinds: bool) -> String {
        if let Some(p) = &self.project {
            let mut out = format!("Project: {}\n", self.root.display());
            for (name, value) in [
                ("Language", &p.language),
                ("Framework", &p.framework),
                ("Build", &p.build),
            ] {
                out.push_str(&format!(
                    "{name}: {}\n",
                    value.as_deref().unwrap_or("unknown")
                ));
            }
            for (title, items) in [
                (
                    "Directories",
                    p.directories
                        .iter()
                        .map(|(k, v)| format!("{k}: {v}"))
                        .collect::<Vec<_>>(),
                ),
                ("Entrypoints", p.entrypoints.iter().cloned().collect()),
                ("Configuration", p.configuration.iter().cloned().collect()),
                ("Generated", p.generated.iter().cloned().collect()),
            ] {
                out.push_str(&format!("{title}:\n"));
                for item in items {
                    out.push_str(&format!("  {item}\n"));
                }
            }
            out.push_str(&format!("Git: {}", p.git.state));
            if let Some(branch) = &p.git.branch {
                out.push_str(&format!(", branch {branch}"));
            }
            if let Some(n) = p.git.modified {
                out.push_str(&format!(", {n} modified"));
            }
            if let Some(n) = p.git.untracked {
                out.push_str(&format!(", {n} untracked"));
            }
            out.push('\n');
            for (group, fields) in &p.evidence {
                for (field, paths) in fields {
                    out.push_str(&format!(
                        "Evidence {group}.{field}: {}\n",
                        paths.iter().cloned().collect::<Vec<_>>().join(", ")
                    ));
                }
            }
            for w in &self.warnings {
                out.push_str(&format!("Warning {}: {}\n", w.code, w.message));
            }
            out
        } else {
            let mut out = String::new();
            for e in &self.entries {
                out.push_str(&format!("{}\t{}", color::kind(e.kind, color_kinds), e.path));
                if let Some(description) = &e.description {
                    out.push('\t');
                    out.push_str(description);
                }
                out.push('\n');
            }
            for w in &self.warnings {
                out.push_str(&format!("Warning {}: {}\n", w.code, w.message));
            }
            out
        }
    }
}

pub struct Scan {
    root: PathBuf,
    limit: usize,
    seen: BTreeSet<PathBuf>,
    dependencies: BTreeSet<PathBuf>,
    report: Report,
}
impl Scan {
    pub fn new(path: &Path, limit: usize) -> Result<Self, (u8, String)> {
        if limit == 0 || limit > 20_000 {
            return Err((2, "--max-entries must be between 1 and 20000".into()));
        }
        let root = path.canonicalize().map_err(|e| {
            let code = if e.kind() == std::io::ErrorKind::PermissionDenied {
                3
            } else {
                2
            };
            (code, format!("{}: {e}", path.display()))
        })?;
        if root.to_str().is_none() {
            return Err((2, "root path is not Unicode".into()));
        }
        let metadata = fs::metadata(&root).map_err(|e| (3, format!("{}: {e}", root.display())))?;
        if !metadata.is_dir() {
            return Err((2, format!("not a directory: {}", root.display())));
        }
        Ok(Self {
            root: root.clone(),
            limit,
            seen: BTreeSet::new(),
            dependencies: BTreeSet::new(),
            report: Report {
                root,
                entries: Vec::new(),
                project: None,
                complete: true,
                truncated: false,
                warnings: Vec::new(),
            },
        })
    }
    fn warn(&mut self, code: &'static str, message: impl Into<String>, path: Option<String>) {
        self.report.complete = false;
        self.report.warnings.push(Warning {
            code,
            message: message.into(),
            path,
        });
    }
    fn inspect(&mut self, rel: &Path) -> Option<Metadata> {
        if let Some(parent) = rel.parent().filter(|p| !p.as_os_str().is_empty())
            && !self
                .inspect(parent)
                .is_some_and(|m| m.is_dir() && !m.file_type().is_symlink())
        {
            return None;
        }
        if !self.seen.contains(rel) && self.seen.len() >= self.limit {
            if !self.report.truncated {
                self.report.truncated = true;
                self.warn("limit_reached", "entry budget exhausted", None);
            }
            return None;
        }
        self.seen.insert(rel.to_path_buf());
        self.dependencies.insert(rel.to_path_buf());
        match fs::symlink_metadata(self.root.join(rel)) {
            Ok(m) => Some(m),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => {
                self.warn(
                    "unreadable_child",
                    e.to_string(),
                    rel.to_str().map(str::to_owned),
                );
                None
            }
        }
    }
    fn children(&mut self, rel: &Path) -> Result<Vec<PathBuf>, String> {
        self.dependencies.insert(rel.to_path_buf());
        let iter = fs::read_dir(self.root.join(rel)).map_err(|e| e.to_string())?;
        let mut paths = Vec::new();
        for item in iter {
            match item {
                Ok(e) => paths.push(rel.join(e.file_name())),
                Err(e) => self.warn(
                    "unreadable_child",
                    e.to_string(),
                    rel.to_str().map(str::to_owned),
                ),
            }
        }
        paths.sort();
        Ok(paths)
    }
    pub fn run(self, context: bool) -> Result<Report, (u8, String)> {
        self.run_tracked(context).map(|(report, _)| report)
    }
    pub fn run_tracked(
        mut self,
        context: bool,
    ) -> Result<(Report, BTreeSet<PathBuf>), (u8, String)> {
        let children = self
            .children(Path::new(""))
            .map_err(|e| (3, format!("cannot read root: {e}")))?;
        for rel in children {
            let Some(name) = rel.file_name().and_then(|n| n.to_str()) else {
                self.warn("unsupported_name", "non-Unicode entry omitted", None);
                continue;
            };
            let name = name.to_string();
            let Some(m) = self.inspect(&rel) else {
                continue;
            };
            let kind = if m.file_type().is_symlink() {
                "symlink"
            } else if m.is_dir() {
                "directory"
            } else if m.is_file() {
                "file"
            } else {
                "other"
            };
            let target = if kind == "symlink" {
                fs::read_link(self.root.join(&rel))
                    .ok()
                    .and_then(|p| p.to_str().map(str::to_owned))
            } else {
                None
            };
            self.report.entries.push(Entry {
                name: name.clone(),
                path: name,
                kind,
                target,
                description: None,
            });
        }
        if !context {
            self.descriptions();
        }
        self.report.entries.sort_by(|a, b| {
            let rank = |kind| match kind {
                "directory" => 0,
                "file" => 2,
                _ => 1,
            };
            (rank(a.kind), &a.name).cmp(&(rank(b.kind), &b.name))
        });
        if context {
            self.project();
        }
        self.report
            .warnings
            .sort_by(|a, b| (&a.code, &a.path, &a.message).cmp(&(&b.code, &b.path, &b.message)));
        Ok((self.report, self.dependencies))
    }
    fn descriptions(&mut self) {
        if !self
            .report
            .entries
            .iter()
            .any(|entry| entry.name == ".au.toml" && entry.kind == "file")
        {
            return;
        }
        const MAX_BYTES: u64 = 65_536;
        let source = (|| {
            let mut bytes = Vec::new();
            fs::File::open(self.root.join(".au.toml"))?
                .take(MAX_BYTES + 1)
                .read_to_end(&mut bytes)?;
            Ok::<_, std::io::Error>(bytes)
        })();
        let bytes = match source {
            Ok(bytes) if bytes.len() as u64 <= MAX_BYTES => bytes,
            Ok(_) => {
                self.warn(
                    "invalid_descriptions",
                    ".au.toml exceeds the 64 KiB read limit",
                    Some(".au.toml".into()),
                );
                return;
            }
            Err(error) => {
                self.warn(
                    "unreadable_child",
                    error.to_string(),
                    Some(".au.toml".into()),
                );
                return;
            }
        };
        let Ok(source) = String::from_utf8(bytes) else {
            self.warn(
                "invalid_descriptions",
                ".au.toml is not UTF-8",
                Some(".au.toml".into()),
            );
            return;
        };
        // An empty scaffold is valid until descriptions have been added.
        if source.trim().is_empty() {
            return;
        }
        let Ok(document) = source.parse::<toml::Table>() else {
            self.warn(
                "invalid_descriptions",
                ".au.toml is not valid TOML",
                Some(".au.toml".into()),
            );
            return;
        };
        let Some(section) = document.get("descriptions") else {
            return;
        };
        let Some(descriptions) = section.as_table() else {
            self.warn(
                "invalid_descriptions",
                ".au.toml [descriptions] must be a table",
                Some(".au.toml".into()),
            );
            return;
        };
        for (name, value) in descriptions {
            let Some(description) = value.as_str().map(str::trim).filter(|text| {
                !text.is_empty()
                    && text.chars().count() <= 240
                    && !text.chars().any(char::is_control)
            }) else {
                self.warn(
                    "invalid_descriptions",
                    format!("description for {name:?} must be a single line of 1–240 characters"),
                    Some(".au.toml".into()),
                );
                continue;
            };
            if let Some(entry) = self
                .report
                .entries
                .iter_mut()
                .find(|entry| entry.name == *name)
            {
                entry.description = Some(description.into());
            }
        }
    }
    fn project(&mut self) {
        let mut p = Project::new();
        for (dir, role) in [
            ("src/main/java", "application source"),
            ("src/main/resources", "configuration"),
            ("src/test/java", "automated tests"),
            ("src", "source"),
            ("tests", "automated tests"),
            ("test", "automated tests"),
        ] {
            if self
                .inspect(Path::new(dir))
                .is_some_and(|m| m.is_dir() && !m.file_type().is_symlink())
            {
                p.directories.insert(dir.into(), role.into());
                p.ev("directories", dir, dir);
            }
        }
        for dir in ["target", "build", "dist", "node_modules", ".venv"] {
            if self
                .inspect(Path::new(dir))
                .is_some_and(|m| m.is_dir() && !m.file_type().is_symlink())
            {
                p.list("generated", &format!("{dir}/"));
            }
        }
        for file in [
            "pom.xml",
            "Cargo.toml",
            "package.json",
            "pyproject.toml",
            "src/main/resources/application.yml",
            "src/main/resources/application.yaml",
            "src/main/resources/application.properties",
            "application.yml",
            "application.yaml",
            "application.properties",
            ".env.example",
        ] {
            if !self.inspect(Path::new(file)).is_some_and(|m| m.is_file()) {
                continue;
            }
            p.list("configuration", file);
            match file {
                "pom.xml" => self.maven(&mut p),
                "Cargo.toml" => self.cargo(&mut p),
                "package.json" => self.node(&mut p),
                "pyproject.toml" => self.python(&mut p),
                _ => {}
            }
        }
        self.java_sources(&mut p);
        p.git = self.git_probe();
        self.report.project = Some(p);
    }
    fn read_limited(&mut self, file: &str, max: u64) -> Option<String> {
        let path = self.root.join(file);
        let data = (|| {
            let mut buf = Vec::new();
            fs::File::open(path)?.take(max + 1).read_to_end(&mut buf)?;
            Ok::<_, std::io::Error>(buf)
        })();
        match data {
            Ok(bytes) if bytes.len() as u64 <= max => match String::from_utf8(bytes) {
                Ok(s) => Some(s),
                Err(_) => {
                    self.warn("invalid_manifest", "file is not UTF-8", Some(file.into()));
                    None
                }
            },
            Ok(_) => {
                self.warn(
                    "invalid_manifest",
                    "file exceeds read limit",
                    Some(file.into()),
                );
                None
            }
            Err(e) => {
                self.warn("unreadable_child", e.to_string(), Some(file.into()));
                None
            }
        }
    }
    fn maven(&mut self, p: &mut Project) {
        let Some(source) = self.read_limited("pom.xml", 1_048_576) else {
            return;
        };
        let Ok(xml) = xml::parse(&source) else {
            self.warn(
                "invalid_manifest",
                "invalid pom.xml",
                Some("pom.xml".into()),
            );
            return;
        };
        if xml.name != "project" {
            self.warn(
                "invalid_manifest",
                "pom.xml has no project root",
                Some("pom.xml".into()),
            );
            return;
        }
        p.fact("build", "Maven", "pom.xml");
        let version = xml.child("properties").and_then(|props| {
            [
                "maven.compiler.release",
                "java.version",
                "maven.compiler.source",
            ]
            .iter()
            .find_map(|key| {
                props
                    .child(key)
                    .map(|n| n.text.trim())
                    .filter(|s| !s.is_empty())
            })
        });
        if let Some(v) = version.filter(|s| s.chars().all(|c| c.is_ascii_digit() || c == '.')) {
            p.fact("language", &format!("Java {v}"), "pom.xml");
        }
        if xml.child("dependencies").is_some_and(|deps| {
            deps.children.iter().any(|d| {
                d.name == "dependency"
                    && d.child("groupId")
                        .is_some_and(|n| n.text.trim() == "org.springframework.boot")
            })
        }) {
            p.fact("framework", "Spring Boot", "pom.xml");
        }
    }
    fn cargo(&mut self, p: &mut Project) {
        let Some(source) = self.read_limited("Cargo.toml", 1_048_576) else {
            return;
        };
        if let Err(e) = source.parse::<toml::Table>() {
            self.warn(
                "invalid_manifest",
                format!("invalid Cargo.toml: {e}"),
                Some("Cargo.toml".into()),
            );
            return;
        }
        p.fact("language", "Rust", "Cargo.toml");
        p.fact("build", "Cargo", "Cargo.toml");
    }
    fn node(&mut self, p: &mut Project) {
        let Some(source) = self.read_limited("package.json", 1_048_576) else {
            return;
        };
        let Ok(doc) = value::parse_json(&source) else {
            self.warn(
                "invalid_manifest",
                "invalid package.json",
                Some("package.json".into()),
            );
            return;
        };
        if !matches!(doc, Value::Map(_)) {
            self.warn(
                "invalid_manifest",
                "package.json must be an object",
                Some("package.json".into()),
            );
            return;
        }
        let mut targets = Vec::new();
        if let Some(s) = doc.get("main").and_then(Value::as_str) {
            targets.push(s.to_string());
        }
        if let Some(Value::String(s)) = doc.get("bin") {
            targets.push(s.clone());
        }
        if let Some(Value::Map(bins)) = doc.get("bin") {
            targets.extend(bins.values().filter_map(Value::as_str).map(str::to_owned));
        }
        for target in targets {
            let clean = target.trim_start_matches("./");
            if safe_rel(clean) && self.inspect(Path::new(clean)).is_some_and(|m| m.is_file()) {
                p.entrypoints.insert(clean.into());
                p.ev("entrypoints", clean, "package.json");
            }
        }
    }
    fn python(&mut self, p: &mut Project) {
        let Some(source) = self.read_limited("pyproject.toml", 1_048_576) else {
            return;
        };
        let Ok(doc) = source.parse::<toml::Table>() else {
            self.warn(
                "invalid_manifest",
                "invalid pyproject.toml",
                Some("pyproject.toml".into()),
            );
            return;
        };
        p.fact("language", "Python", "pyproject.toml");
        if let Some(backend) = doc
            .get("build-system")
            .and_then(|v| v.get("build-backend"))
            .and_then(toml::Value::as_str)
        {
            p.fact("build", backend, "pyproject.toml");
        }
        if let Some(scripts) = doc
            .get("project")
            .and_then(|v| v.get("scripts"))
            .and_then(toml::Value::as_table)
        {
            for target in scripts.values().filter_map(toml::Value::as_str) {
                p.entrypoints.insert(target.into());
                p.ev("entrypoints", target, "pyproject.toml");
            }
        }
    }
    fn java_sources(&mut self, p: &mut Project) {
        let base = Path::new("src/main/java");
        if !self
            .inspect(base)
            .is_some_and(|m| m.is_dir() && !m.file_type().is_symlink())
        {
            return;
        }
        let mut stack = vec![(base.to_path_buf(), 0)];
        while let Some((dir, depth)) = stack.pop() {
            if self.report.truncated {
                break;
            }
            let children = match self.children(&dir) {
                Ok(c) => c,
                Err(e) => {
                    self.warn("unreadable_child", e, dir.to_str().map(str::to_owned));
                    continue;
                }
            };
            for rel in children {
                let Some(path) = rel.to_str() else {
                    self.warn("unsupported_name", "non-Unicode entry omitted", None);
                    continue;
                };
                let path = path.replace('\\', "/");
                let Some(m) = self.inspect(&rel) else {
                    continue;
                };
                if m.file_type().is_symlink() {
                    continue;
                }
                if m.is_dir() && depth < 12 {
                    stack.push((rel, depth + 1));
                } else if m.is_file() && path.ends_with(".java") {
                    let Some(source) = self.read_limited(&path, 262_144) else {
                        continue;
                    };
                    if java_entrypoint(&source) {
                        p.fact("framework", "Spring Boot", &path);
                        p.entrypoints.insert(path.clone());
                        p.ev("entrypoints", &path, &path);
                    }
                }
            }
        }
    }
    fn git_probe(&mut self) -> Git {
        let root = self.root.clone();
        git::probe(&root, |code, message| self.warn(code, message, None))
    }
}

fn safe_rel(s: &str) -> bool {
    let path = Path::new(s);
    !path.is_absolute()
        && !s.is_empty()
        && path
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
}

fn java_entrypoint(source: &str) -> bool {
    let mut clean = String::with_capacity(source.len());
    let bytes = source.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(b"//") {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            clean.push(' ');
        } else if bytes[i..].starts_with(b"/*") {
            i += 2;
            while i + 1 < bytes.len() && !bytes[i..].starts_with(b"*/") {
                i += 1;
            }
            i = (i + 2).min(bytes.len());
            clean.push(' ');
        } else if bytes[i] == b'"' || bytes[i] == b'\'' {
            let q = bytes[i];
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    i = (i + 2).min(bytes.len());
                } else if bytes[i] == q {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
            clean.push(' ');
        } else {
            clean.push(bytes[i] as char);
            i += 1;
        }
    }
    let mut tokens = Vec::<String>::new();
    let mut word = String::new();
    for c in clean.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            word.push(c);
        } else {
            if !word.is_empty() {
                tokens.push(std::mem::take(&mut word));
            }
            if matches!(c, '@' | '{' | '}' | '(' | ')' | ';') {
                tokens.push(c.to_string());
            }
        }
    }
    if !word.is_empty() {
        tokens.push(word);
    }
    for annotation in 0..tokens.len().saturating_sub(1) {
        if tokens[annotation] != "@" || tokens[annotation + 1] != "SpringBootApplication" {
            continue;
        }
        let Some(class_at) =
            ((annotation + 2)..tokens.len().min(annotation + 34)).find(|&i| tokens[i] == "class")
        else {
            continue;
        };
        let Some(open) = ((class_at + 1)..tokens.len()).find(|&i| tokens[i] == "{") else {
            continue;
        };
        let mut depth = 1;
        for i in open + 1..tokens.len() {
            match tokens[i].as_str() {
                "{" => depth += 1,
                "}" => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => {}
            }
            if depth == 1
                && tokens
                    .get(i..i + 5)
                    .is_some_and(|w| w == ["public", "static", "void", "main", "("])
            {
                return true;
            }
        }
    }
    false
}

mod xml {
    #[derive(Default)]
    pub struct Node {
        pub name: String,
        pub text: String,
        pub children: Vec<Node>,
    }
    impl Node {
        pub fn child(&self, name: &str) -> Option<&Node> {
            self.children.iter().find(|c| c.name == name)
        }
    }
    pub fn parse(source: &str) -> Result<Node, ()> {
        let mut stack: Vec<Node> = Vec::new();
        let mut root = None;
        let mut rest = source;
        while let Some(start) = rest.find('<') {
            if let Some(parent) = stack.last_mut() {
                parent.text.push_str(&rest[..start]);
            } else if !rest[..start].trim().is_empty() {
                return Err(());
            }
            rest = &rest[start..];
            if rest.starts_with("<!--") {
                let end = rest.find("-->").ok_or(())? + 3;
                rest = &rest[end..];
                continue;
            }
            if rest.starts_with("<?") {
                let end = rest.find("?>").ok_or(())? + 2;
                rest = &rest[end..];
                continue;
            }
            if rest.starts_with("<!") {
                return Err(());
            }
            let end = rest.find('>').ok_or(())?;
            let raw = rest[1..end].trim();
            rest = &rest[end + 1..];
            if let Some(closing) = raw.strip_prefix('/') {
                let node = stack.pop().ok_or(())?;
                if node.name != closing.trim() {
                    return Err(());
                }
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                } else if root.replace(node).is_some() {
                    return Err(());
                }
            } else {
                let self_close = raw.ends_with('/');
                let name = raw
                    .trim_end_matches('/')
                    .split_whitespace()
                    .next()
                    .ok_or(())?;
                if name.is_empty() {
                    return Err(());
                }
                let node = Node {
                    name: name.into(),
                    ..Node::default()
                };
                if self_close {
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(node);
                    } else if root.replace(node).is_some() {
                        return Err(());
                    }
                } else {
                    stack.push(node);
                }
            }
        }
        if !stack.is_empty() || !rest.trim().is_empty() {
            return Err(());
        }
        root.ok_or(())
    }
}

mod git {
    use super::Git;
    use std::{
        io::Read,
        path::Path,
        process::{Command, Stdio},
        thread,
        time::{Duration, Instant},
    };
    fn run(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
        let mut child = Command::new("git")
            .arg("--no-optional-locks")
            .args(["-c", "core.fsmonitor=false"])
            .args(args)
            .current_dir(root)
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_TERMINAL_PROMPT", "0")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        let mut stdout = child.stdout.take().ok_or("Git output unavailable")?;
        let reader = thread::spawn(move || -> Result<Vec<u8>, String> {
            let mut bytes = Vec::new();
            let mut chunk = [0u8; 8192];
            let mut oversized = false;
            loop {
                let n = stdout.read(&mut chunk).map_err(|e| e.to_string())?;
                if n == 0 {
                    break;
                }
                if bytes.len() + n <= 16 * 1024 * 1024 {
                    bytes.extend_from_slice(&chunk[..n]);
                } else {
                    oversized = true;
                }
            }
            if oversized {
                Err("Git output exceeds 16 MiB".into())
            } else {
                Ok(bytes)
            }
        });
        let start = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    let bytes = reader.join().map_err(|_| "Git reader failed")??;
                    if status.success() {
                        return Ok(bytes);
                    }
                    return Err("Git command failed".into());
                }
                Ok(None) if start.elapsed() < Duration::from_secs(2) => {
                    thread::sleep(Duration::from_millis(20))
                }
                Ok(None) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("Git command timed out".into());
                }
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(e.to_string());
                }
            }
        }
    }
    pub fn probe(root: &Path, mut warn: impl FnMut(&'static str, String)) -> Git {
        let empty = |state| Git {
            state,
            branch: None,
            modified: None,
            untracked: None,
        };
        let top = match run(root, &["rev-parse", "--show-toplevel"]) {
            Ok(b) => b,
            Err(e) => {
                if e == "Git command failed" {
                    if run(root, &["rev-parse", "--is-bare-repository"])
                        .ok()
                        .is_some_and(|b| b.starts_with(b"true"))
                    {
                        warn(
                            "git_unavailable",
                            "bare Git repository has no working tree".into(),
                        );
                        return empty("unavailable");
                    }
                    return empty("not_repository");
                }
                warn("git_unavailable", e);
                return empty("unavailable");
            }
        };
        let top = String::from_utf8_lossy(&top).trim().to_string();
        if std::fs::canonicalize(top).ok().as_deref() != Some(root) {
            return empty("not_repository");
        }
        let branch = run(root, &["symbolic-ref", "--quiet", "--short", "HEAD"])
            .ok()
            .and_then(|b| String::from_utf8(b).ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        if branch.is_none() {
            warn("detached_head", "Git HEAD has no branch".into());
        }
        let status = match run(
            root,
            &["status", "--porcelain=v1", "-z", "--untracked-files=all"],
        ) {
            Ok(b) => b,
            Err(e) => {
                warn("git_unavailable", e);
                return empty("unavailable");
            }
        };
        let mut modified = 0;
        let mut untracked = 0;
        let mut parts = status.split(|b| *b == 0).filter(|b| !b.is_empty());
        while let Some(part) = parts.next() {
            if part.starts_with(b"?? ") {
                untracked += 1;
            } else {
                modified += 1;
                if part.first().is_some_and(|b| *b == b'R' || *b == b'C')
                    || part.get(1).is_some_and(|b| *b == b'R' || *b == b'C')
                {
                    parts.next();
                }
            }
        }
        Git {
            state: "available",
            branch,
            modified: Some(modified),
            untracked: Some(untracked),
        }
    }
}
