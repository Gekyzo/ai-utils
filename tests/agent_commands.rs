use auls::value::{self, Value};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
use tempfile::tempdir;

fn run(bin: &str, args: &[&str]) -> Output {
    let path = match bin {
        "aucat" => env!("CARGO_BIN_EXE_aucat"),
        "aufind" => env!("CARGO_BIN_EXE_aufind"),
        "audiff" => env!("CARGO_BIN_EXE_audiff"),
        _ => unreachable!(),
    };
    Command::new(path).args(args).output().unwrap()
}

fn json(output: &Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    value::parse_json(std::str::from_utf8(&output.stdout).unwrap()).unwrap()
}

fn git(path: &Path, args: &[&str]) {
    let result = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(args)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn aucat_returns_exact_ranges_and_symbol_source() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("sample.rs");
    let source = "fn first() {\r\n    println!(\"a\");\r\n}\r\n\r\nfn second() {}\r\n";
    fs::write(&path, source).unwrap();
    let name = path.to_str().unwrap();

    let range = json(&run("aucat", &[name, "--lines", "2:3"]));
    assert_eq!(
        range.get("content").unwrap().as_str(),
        Some("    println!(\"a\");\r\n}\r\n")
    );

    let outline = json(&run("aucat", &[name, "--outline"]));
    assert_eq!(outline.get("items").unwrap().as_list().unwrap().len(), 2);
    let symbol = json(&run("aucat", &[name, "--symbol", "second"]));
    let item = &symbol.get("items").unwrap().as_list().unwrap()[0];
    assert_eq!(
        item.get("content").unwrap().as_str(),
        Some("fn second() {}\r\n")
    );

    let invalid = run("aucat", &[name, "--lines", "3:20"]);
    assert_eq!(invalid.status.code(), Some(2));
}

#[test]
fn aufind_ranks_verified_locations_and_reports_limits() {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("src")).unwrap();
    fs::write(
        dir.path().join("src/authentication.rs"),
        "fn authenticate_request() {}\n",
    )
    .unwrap();
    fs::write(dir.path().join("src/other.rs"), "request handling\n").unwrap();
    let root = dir.path().to_str().unwrap();
    let result = json(&run("aufind", &["authentication request", "--root", root]));
    let results = result.get("results").unwrap().as_list().unwrap();
    assert_eq!(
        results[0].get("path").unwrap().as_str(),
        Some("src/authentication.rs")
    );
    assert_eq!(results[0].get("line").unwrap().as_str(), Some("1"));
    assert_eq!(result.get("complete"), Some(&Value::Bool(true)));

    let limited = json(&run(
        "aufind",
        &["request", "--root", root, "--max-files", "1"],
    ));
    assert_eq!(limited.get("truncated"), Some(&Value::Bool(true)));

    fs::write(
        dir.path().join("large.txt"),
        "request handling beyond the read cap\n",
    )
    .unwrap();
    let skipped = json(&run(
        "aufind",
        &["request", "--root", root, "--max-read-bytes", "8"],
    ));
    assert_eq!(skipped.get("complete"), Some(&Value::Bool(false)));
    assert_eq!(skipped.get("content_skipped").unwrap().as_str(), Some("3"));
}

#[test]
fn audiff_reports_declaration_evidence_without_claiming_validation() {
    let dir = tempdir().unwrap();
    git(dir.path(), &["init", "-q"]);
    let path = dir.path().join("src.rs");
    fs::write(
        &path,
        "pub fn greet(name: &str) -> String {\n    name.into()\n}\n",
    )
    .unwrap();
    git(dir.path(), &["add", "src.rs"]);
    git(
        dir.path(),
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "commit",
            "-qm",
            "Initial",
        ],
    );
    fs::write(
        &path,
        "pub fn greet(name: &str, times: usize) -> String {\n    name.repeat(times)\n}\n",
    )
    .unwrap();
    fs::write(dir.path().join("untracked.rs"), "fn extra() {}\n").unwrap();

    let result = json(&run(
        "audiff",
        &[
            "--root",
            dir.path().to_str().unwrap(),
            "--patch",
            "--semantic",
        ],
    ));
    let files = result.get("files").unwrap().as_list().unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].get("path").unwrap().as_str(), Some("src.rs"));
    let declarations = files[0].get("declarations").unwrap().as_list().unwrap();
    assert_eq!(declarations.len(), 1);
    assert_eq!(
        declarations[0].get("change").unwrap().as_str(),
        Some("changed")
    );
    assert_eq!(declarations[0].get("old_line").unwrap().as_str(), Some("1"));
    assert_eq!(declarations[0].get("new_line").unwrap().as_str(), Some("1"));
    assert!(
        result
            .get("patch")
            .unwrap()
            .as_str()
            .unwrap()
            .contains("+pub fn greet")
    );
    assert_eq!(
        result
            .get("validation")
            .unwrap()
            .get("tests")
            .unwrap()
            .as_str(),
        Some("not_run")
    );
}
