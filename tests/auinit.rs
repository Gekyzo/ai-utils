use std::{fs, path::Path, process::Command};
use tempfile::tempdir;

fn run(path: &Path) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_auinit"))
        .arg(path)
        .output()
        .unwrap()
}

#[test]
fn creates_empty_scaffold_and_prints_usable_prompt() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("example.txt"), "Example content").unwrap();

    let result = run(dir.path());
    assert!(result.status.success());
    assert_eq!(fs::read(dir.path().join(".auls.toml")).unwrap(), b"");
    let stdout = String::from_utf8(result.stdout).unwrap();
    assert!(stdout.contains("Fill .auls.toml"));
    assert!(stdout.contains("Prompt for an LLM:"));
    assert!(stdout.contains("[descriptions]"));
    assert!(stdout.contains("at most 240 characters"));
    assert!(stdout.contains(&dir.path().canonicalize().unwrap().display().to_string()));

    let report = auls::Scan::new(dir.path(), 100)
        .unwrap()
        .run(false)
        .unwrap();
    assert!(report.complete);
    assert!(report.warnings.is_empty());
}

#[test]
fn rerun_preserves_existing_descriptions() {
    let dir = tempdir().unwrap();
    let destination = dir.path().join(".auls.toml");
    let source = "[descriptions]\nitem = 'Existing description'\n";
    fs::write(&destination, source).unwrap();

    let result = run(dir.path());
    assert!(result.status.success());
    assert_eq!(fs::read_to_string(destination).unwrap(), source);
    assert!(
        String::from_utf8(result.stdout)
            .unwrap()
            .contains("Already exists:")
    );
}

#[test]
fn rejects_non_directory_and_scaffold_name_collision() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("file");
    fs::write(&file, "content").unwrap();
    let result = run(&file);
    assert_eq!(result.status.code(), Some(2));

    fs::create_dir(dir.path().join(".auls.toml")).unwrap();
    let result = run(dir.path());
    assert_eq!(result.status.code(), Some(2));
    assert!(
        String::from_utf8(result.stderr)
            .unwrap()
            .contains("exists but is not a regular file")
    );
}
