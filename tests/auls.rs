use auls::{
    Scan,
    value::{self, Value},
};
use std::{fs, path::Path, process::Command};
use tempfile::tempdir;

fn write(root: &Path, path: &str, content: &str) {
    let dest = root.join(path);
    fs::create_dir_all(dest.parent().unwrap()).unwrap();
    fs::write(dest, content).unwrap();
}
fn scan(root: &Path, project: bool, max: usize) -> auls::Report {
    Scan::new(root, max).unwrap().run(project).unwrap()
}
fn git(root: &Path, args: &[&str]) {
    let result = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "git: {}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn plain_listing_is_sorted_and_does_not_recurse() {
    let dir = tempdir().unwrap();
    write(dir.path(), "z.txt", "z");
    write(dir.path(), "z_dir/nested.txt", "z");
    write(dir.path(), "a_dir/nested.txt", "a");
    write(dir.path(), ".hidden", "h");
    let report = scan(dir.path(), false, 100);
    let names: Vec<_> = report.entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["a_dir", "z_dir", ".hidden", "z.txt"]);
    assert!(report.project.is_none());
    assert!(!value::json(&report.to_value()).contains("nested.txt"));
    assert!(value::yaml(&report.to_value()).contains("entries:"));
}

#[test]
fn descriptions_come_from_the_listed_directory_only() {
    let dir = tempdir().unwrap();
    write(
        dir.path(),
        ".au.toml",
        "[descriptions]\nsrc = 'Application source'\n'Cargo.toml' = 'Rust package manifest'\n'lib.rs' = 'Not a direct child'\n",
    );
    write(dir.path(), "Cargo.toml", "[package]\nname = 'demo'\n");
    write(
        dir.path(),
        "src/.au.toml",
        "[descriptions]\n'lib.rs' = 'Library API'\n",
    );
    write(dir.path(), "src/lib.rs", "");

    let report = scan(dir.path(), false, 100);
    assert!(report.complete);
    assert_eq!(
        report.to_value().get("schema_version"),
        Some(&Value::Number(2))
    );
    assert_eq!(
        report
            .entries
            .iter()
            .find(|e| e.name == "src")
            .unwrap()
            .description
            .as_deref(),
        Some("Application source")
    );
    assert_eq!(
        report
            .entries
            .iter()
            .find(|e| e.name == "Cargo.toml")
            .unwrap()
            .description
            .as_deref(),
        Some("Rust package manifest")
    );
    assert!(!value::json(&report.to_value()).contains("Library API"));
    let yaml = value::yaml(&report.to_value());
    assert!(yaml.contains(
        "  - name: src\n    path: src\n    kind: directory\n    description: Application source\n"
    ));
    assert!(
        value::yaml_with_color(&report.to_value(), true)
            .contains("\x1b[90mdescription:\x1b[0m Application source\n")
    );
    let json = value::json(&report.to_value());
    assert!(json.contains("\"name\":\"src\",\"path\":\"src\",\"kind\":\"directory\",\"description\":\"Application source\""));
    assert!(
        report
            .text()
            .contains("directory\tsrc\tApplication source\n")
    );
    assert!(
        report
            .text_with_kind_color(true)
            .contains("\tsrc\tApplication source\n")
    );

    let nested = scan(&dir.path().join("src"), false, 100);
    assert_eq!(
        nested
            .entries
            .iter()
            .find(|e| e.name == "lib.rs")
            .unwrap()
            .description
            .as_deref(),
        Some("Library API")
    );
    assert!(nested.text().contains("file\tlib.rs\tLibrary API\n"));
    let project = scan(dir.path(), true, 100);
    assert!(project.complete);
    assert!(project.entries.iter().all(|e| e.description.is_none()));
    let project_yaml = value::yaml_with_color(&project.to_value(), true);
    assert!(project_yaml.contains("\x1b[90mproject:\x1b[0m\n"));
    assert!(project_yaml.contains("\x1b[90mlanguage:\x1b[0m"));
}

#[test]
fn shared_au_config_does_not_require_descriptions() {
    let dir = tempdir().unwrap();
    write(dir.path(), ".au.toml", "[future_command]\nvalue = 'kept'\n");
    let report = scan(dir.path(), false, 100);
    assert!(report.complete);
    assert!(report.warnings.is_empty());
}

#[test]
fn invalid_descriptions_are_partial_and_do_not_hide_entries() {
    let dir = tempdir().unwrap();
    write(dir.path(), ".au.toml", "[descriptions]\nitem = 5\n");
    write(dir.path(), "item", "");
    let report = scan(dir.path(), false, 100);
    assert!(!report.complete);
    assert_eq!(report.entries.len(), 2);
    assert!(report.entries.iter().all(|e| e.description.is_none()));
    assert!(
        report
            .warnings
            .iter()
            .any(|w| w.code == "invalid_descriptions")
    );
    let colored = value::yaml_with_color(&report.to_value(), true);
    assert!(colored.contains("  - \x1b[90mcode:\x1b[0m invalid_descriptions\n"));
    assert!(colored.contains("\x1b[90mpath:\x1b[0m .au.toml\n"));

    write(dir.path(), ".au.toml", "[descriptions\n");
    let report = scan(dir.path(), false, 100);
    assert!(!report.complete);
    assert!(
        report
            .warnings
            .iter()
            .any(|w| w.code == "invalid_descriptions")
    );
}

#[test]
fn report_metadata_precedes_entries_in_yaml_and_json() {
    let dir = tempdir().unwrap();
    write(dir.path(), "item.txt", "x");
    let report = scan(dir.path(), false, 100);
    let value = report.to_value();

    let yaml = value::yaml(&value);
    let yaml_keys: Vec<_> = yaml
        .lines()
        .filter(|line| !line.starts_with(' '))
        .map(|line| line.split(':').next().unwrap())
        .collect();
    assert_eq!(
        yaml_keys,
        [
            "root",
            "complete",
            "truncated",
            "warnings",
            "schema_version",
            "entries"
        ]
    );

    let json = value::json(&value);
    let mut previous = 0;
    for key in [
        "root",
        "complete",
        "truncated",
        "warnings",
        "schema_version",
        "entries",
    ] {
        let position = json.find(&format!("\"{key}\":")).unwrap();
        assert!(position >= previous, "{key} is out of order");
        previous = position;
    }
}

#[test]
fn listing_colors_only_directory_and_file_kinds() {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("folder")).unwrap();
    write(dir.path(), "file.txt", "x");
    let report = scan(dir.path(), false, 100);

    let plain_yaml = value::yaml(&report.to_value());
    let colored_yaml = value::yaml_with_color(&report.to_value(), true);
    assert_eq!(colored_yaml.matches("\x1b[94m").count(), 1);
    assert_eq!(colored_yaml.matches("\x1b[92m").count(), 2);
    assert!(colored_yaml.contains("\x1b[90mroot:\x1b[0m "));
    assert!(colored_yaml.contains("\x1b[90mwarnings:\x1b[0m []\n"));
    assert!(colored_yaml.contains("\x1b[90mschema_version:\x1b[0m 2\n"));
    assert!(colored_yaml.contains("\x1b[90mcomplete:\x1b[0m \x1b[92mtrue\x1b[0m\n"));
    assert!(colored_yaml.contains("\x1b[90mentries:\x1b[0m\n"));
    assert!(colored_yaml.contains("\x1b[90mkind:\x1b[0m \x1b[94mdirectory\x1b[0m\n"));
    assert!(colored_yaml.contains("\x1b[90mkind:\x1b[0m \x1b[92mfile\x1b[0m\n"));
    assert!(colored_yaml.contains("\x1b[90mname:\x1b[0m folder\n"));
    assert!(colored_yaml.contains("\x1b[90mpath:\x1b[0m file.txt\n"));
    assert_eq!(
        colored_yaml
            .replace("\x1b[94m", "")
            .replace("\x1b[92m", "")
            .replace("\x1b[90m", "")
            .replace("\x1b[0m", ""),
        plain_yaml
    );

    let plain_text = report.text();
    let colored_text = report.text_with_kind_color(true);
    assert!(colored_text.contains("\x1b[94mdirectory\x1b[0m\tfolder\n"));
    assert!(colored_text.contains("\x1b[92mfile\x1b[0m\tfile.txt\n"));
    assert_eq!(
        colored_text
            .replace("\x1b[94m", "")
            .replace("\x1b[92m", "")
            .replace("\x1b[0m", ""),
        plain_text
    );

    let bin = env!("CARGO_BIN_EXE_auls");
    let piped = Command::new(bin).arg(dir.path()).output().unwrap();
    assert!(piped.status.success());
    assert!(!piped.stdout.contains(&0x1b));
}

#[test]
fn incomplete_value_is_bright_red() {
    let report = value::map([
        ("complete", Value::Bool(false)),
        ("truncated", Value::Bool(false)),
    ]);
    assert_eq!(
        value::yaml_with_color(&report, true),
        "\x1b[90mcomplete:\x1b[0m \x1b[91mfalse\x1b[0m\n\x1b[90mtruncated:\x1b[0m false\n"
    );
    assert_eq!(value::yaml(&report), "complete: false\ntruncated: false\n");
}

#[test]
fn maven_summary_requires_evidence() {
    let dir = tempdir().unwrap();
    write(
        dir.path(),
        "pom.xml",
        "<project><properties><java.version>21</java.version></properties><dependencies><dependency><groupId>org.springframework.boot</groupId><artifactId>spring-boot-starter</artifactId></dependency></dependencies></project>",
    );
    write(
        dir.path(),
        "src/main/java/com/example/Application.java",
        "@SpringBootApplication class Application { public static void main(String[] args) {} }",
    );
    write(
        dir.path(),
        "src/main/resources/application.yml",
        "app: test",
    );
    fs::create_dir(dir.path().join("target")).unwrap();
    let report = scan(dir.path(), true, 100);
    let p = report.project.unwrap();
    assert_eq!(p.language.as_deref(), Some("Java 21"));
    assert_eq!(p.framework.as_deref(), Some("Spring Boot"));
    assert_eq!(p.build.as_deref(), Some("Maven"));
    assert!(
        p.entrypoints
            .contains("src/main/java/com/example/Application.java")
    );
    assert!(p.generated.contains("target/"));
    assert_eq!(p.evidence["project"]["framework"].len(), 2);
}

#[test]
fn no_framework_from_parent_or_comments() {
    let dir = tempdir().unwrap();
    write(
        dir.path(),
        "pom.xml",
        "<project><parent><artifactId>spring-boot-starter-parent</artifactId></parent></project>",
    );
    write(
        dir.path(),
        "src/main/java/App.java",
        "// @SpringBootApplication public static void main(String[] args)\nclass App {} ",
    );
    let p = scan(dir.path(), true, 100).project.unwrap();
    assert!(p.framework.is_none());
    assert!(p.entrypoints.is_empty());
}

#[test]
fn node_and_python_entrypoints_are_declared() {
    let node = tempdir().unwrap();
    write(
        node.path(),
        "package.json",
        r#"{"main":"./lib/index.js","bin":{"app":"bin/app.js"},"description":"\uD83D\uDE80"}"#,
    );
    write(node.path(), "lib/index.js", "");
    write(node.path(), "bin/app.js", "");
    let p = scan(node.path(), true, 100).project.unwrap();
    assert!(p.entrypoints.contains("lib/index.js"));
    assert!(p.entrypoints.contains("bin/app.js"));
    let py = tempdir().unwrap();
    write(
        py.path(),
        "pyproject.toml",
        "[project.scripts]\napp = 'pkg.cli:main'\n[build-system]\nbuild-backend = 'setuptools.build_meta'\n",
    );
    let p = scan(py.path(), true, 100).project.unwrap();
    assert_eq!(p.language.as_deref(), Some("Python"));
    assert!(p.entrypoints.contains("pkg.cli:main"));
}

#[test]
fn invalid_manifest_and_budget_are_partial() {
    let dir = tempdir().unwrap();
    write(dir.path(), "Cargo.toml", "[package");
    let report = scan(dir.path(), true, 100);
    assert!(!report.complete);
    assert!(report.warnings.iter().any(|w| w.code == "invalid_manifest"));
    write(dir.path(), "a", "");
    write(dir.path(), "b", "");
    let report = scan(dir.path(), false, 1);
    assert!(report.truncated);
    assert!(!report.complete);
    assert_eq!(report.entries.len(), 1);
    assert!(value::parse_json(&value::json(&report.to_value())).is_ok());
}

#[test]
fn malformed_pom_does_not_claim_maven() {
    let dir = tempdir().unwrap();
    write(dir.path(), "pom.xml", "<project><properties></project>");
    let report = scan(dir.path(), true, 100);
    assert!(!report.complete);
    assert!(report.project.unwrap().build.is_none());
    assert!(report.warnings.iter().any(|w| w.code == "invalid_manifest"));
}

#[test]
fn git_counts_and_detached_branch() {
    let dir = tempdir().unwrap();
    git(dir.path(), &["init", "-q"]);
    write(dir.path(), "tracked", "a");
    git(dir.path(), &["add", "tracked"]);
    git(
        dir.path(),
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "commit",
            "-qm",
            "initial",
        ],
    );
    write(dir.path(), "tracked", "b");
    write(dir.path(), "new", "x");
    let p = scan(dir.path(), true, 100).project.unwrap();
    assert_eq!(p.git.state, "available");
    assert_eq!(p.git.modified, Some(1));
    assert_eq!(p.git.untracked, Some(1));
    git(dir.path(), &["checkout", "-q", "--detach"]);
    let report = scan(dir.path(), true, 100);
    assert!(report.project.unwrap().git.branch.is_none());
    assert!(report.warnings.iter().any(|w| w.code == "detached_head"));
}

#[test]
fn invalid_root_and_limit_have_usage_error() {
    let dir = tempdir().unwrap();
    assert_eq!(
        Scan::new(&dir.path().join("missing"), 100).err().unwrap().0,
        2
    );
    assert_eq!(Scan::new(dir.path(), 0).err().unwrap().0, 2);
}

#[test]
fn cli_defaults_to_yaml_and_json_is_opt_in() {
    let dir = tempdir().unwrap();
    write(
        dir.path(),
        "Cargo.toml",
        "[package]\nname = 'demo'\nversion = '0.1.0'\n",
    );
    let bin = env!("CARGO_BIN_EXE_auls");
    let yaml = Command::new(bin)
        .arg(dir.path())
        .args(["--context", "project"])
        .output()
        .unwrap();
    assert!(yaml.status.success());
    let yaml = String::from_utf8(yaml.stdout).unwrap();
    assert!(yaml.contains("project:\n"));
    assert!(yaml.contains("language: Rust\n"));
    let json = Command::new(bin)
        .arg(dir.path())
        .args(["--context", "project", "--format", "json"])
        .output()
        .unwrap();
    assert!(json.status.success());
    let doc = value::parse_json(&String::from_utf8(json.stdout).unwrap()).unwrap();
    assert_eq!(
        doc.get("project")
            .unwrap()
            .get("language")
            .and_then(Value::as_str),
        Some("Rust")
    );
    let bad = Command::new(bin)
        .args(["--max-entries", "0"])
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(2));
}

#[cfg(unix)]
#[test]
fn symlinks_are_listed_without_traversal() {
    use std::os::unix::fs::symlink;
    let dir = tempdir().unwrap();
    symlink(".", dir.path().join("loop")).unwrap();
    let report = scan(dir.path(), true, 100);
    assert!(report.complete);
    assert!(report.project.unwrap().directories.is_empty());
    fs::create_dir(dir.path().join("z_dir")).unwrap();
    write(dir.path(), "a_file", "x");
    let entries = scan(dir.path(), false, 100).entries;
    let kinds: Vec<_> = entries.iter().map(|e| e.kind).collect();
    assert_eq!(kinds, ["directory", "symlink", "file"]);
}

#[cfg(unix)]
#[test]
fn project_scan_does_not_follow_symlinked_source_root() {
    use std::os::unix::fs::symlink;
    let outside = tempdir().unwrap();
    write(
        outside.path(),
        "main/java/App.java",
        "@SpringBootApplication class App { public static void main(String[] args) {} }",
    );
    let dir = tempdir().unwrap();
    symlink(outside.path(), dir.path().join("src")).unwrap();
    let p = scan(dir.path(), true, 100).project.unwrap();
    assert!(p.directories.is_empty());
    assert!(p.entrypoints.is_empty());
    assert!(p.framework.is_none());
}

#[test]
fn serializers_escape_strings() {
    let v = value::string("a:\n\"b\"");
    assert_eq!(value::parse_json(&value::json(&v)), Ok(v.clone()));
    assert_eq!(value::yaml(&v), "\"a:\\n\\\"b\\\"\"\n");
    assert_eq!(
        value::parse_json(r#"{"x": [true, null, "\uD83D\uDE80"]}"#)
            .unwrap()
            .get("x")
            .and_then(Value::as_list)
            .unwrap()
            .len(),
        3
    );
    assert!(value::parse_json(r#"{"version": 01}"#).is_err());
}
