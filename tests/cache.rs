use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
use tempfile::tempdir;

fn run(bin: &str, root: &Path, cache: &Path, args: &[&str]) -> Output {
    Command::new(bin)
        .arg(root)
        .args(args)
        .env("XDG_CACHE_HOME", cache)
        .output()
        .unwrap()
}
fn status(output: &Output, expected: &str) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(expected),
        "expected {expected}, got {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn plain_cache_hits_and_invalidates_on_directory_and_description_changes() {
    let dir = tempdir().unwrap();
    let cache = tempdir().unwrap();
    let bin = env!("CARGO_BIN_EXE_auls");
    fs::write(dir.path().join("item"), "first").unwrap();
    let args = ["--format", "json", "--cache-status"];
    status(&run(bin, dir.path(), cache.path(), &args), "cache miss");
    status(&run(bin, dir.path(), cache.path(), &args), "cache hit");

    fs::write(dir.path().join("added"), "new").unwrap();
    let changed = run(bin, dir.path(), cache.path(), &args);
    status(&changed, "cache miss");
    assert!(String::from_utf8_lossy(&changed.stdout).contains("added"));

    fs::write(
        dir.path().join(".au.toml"),
        "[descriptions]\nitem = 'first'\n",
    )
    .unwrap();
    status(&run(bin, dir.path(), cache.path(), &args), "cache miss");
    let hit = run(bin, dir.path(), cache.path(), &args);
    status(&hit, "cache hit");
    let uncached = run(
        bin,
        dir.path(),
        cache.path(),
        &["--format", "json", "--cache", "off"],
    );
    assert_eq!(hit.stdout, uncached.stdout);
    let text_hit = run(bin, dir.path(), cache.path(), &["--format", "text"]);
    let text_uncached = run(
        bin,
        dir.path(),
        cache.path(),
        &["--format", "text", "--cache", "off"],
    );
    assert_eq!(text_hit.stdout, text_uncached.stdout);
    fs::write(
        dir.path().join(".au.toml"),
        "[descriptions]\nitem = 'later'\n",
    )
    .unwrap();
    let changed = run(bin, dir.path(), cache.path(), &args);
    status(&changed, "cache miss");
    assert!(String::from_utf8_lossy(&changed.stdout).contains("later"));
    status(
        &run(
            bin,
            dir.path(),
            cache.path(),
            &["--cache", "off", "--cache-status"],
        ),
        "cache disabled",
    );
}

#[test]
fn project_cache_refreshes_manifest_and_git_state() {
    let dir = tempdir().unwrap();
    let cache = tempdir().unwrap();
    let bin = env!("CARGO_BIN_EXE_auls");
    let git = Command::new("git")
        .arg("init")
        .arg("-q")
        .arg(dir.path())
        .status()
        .unwrap();
    assert!(git.success());
    fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nname='one'\nversion='0.1.0'\n",
    )
    .unwrap();
    let args = ["--context", "project", "--format", "json", "--cache-status"];
    status(&run(bin, dir.path(), cache.path(), &args), "cache miss");
    let hit = run(bin, dir.path(), cache.path(), &args);
    status(&hit, "cache hit");
    let uncached = run(
        bin,
        dir.path(),
        cache.path(),
        &["--context", "project", "--format", "json", "--cache", "off"],
    );
    assert_eq!(hit.stdout, uncached.stdout);
    let text_hit = run(
        bin,
        dir.path(),
        cache.path(),
        &["--context", "project", "--format", "text"],
    );
    let text_uncached = run(
        bin,
        dir.path(),
        cache.path(),
        &["--context", "project", "--format", "text", "--cache", "off"],
    );
    assert_eq!(text_hit.stdout, text_uncached.stdout);
    assert!(String::from_utf8_lossy(&hit.stdout).contains("\"language\":\"Rust\""));

    assert!(
        Command::new("git")
            .args(["add", "Cargo.toml"])
            .current_dir(dir.path())
            .status()
            .unwrap()
            .success()
    );
    let git_changed = run(bin, dir.path(), cache.path(), &args);
    status(&git_changed, "cache hit");
    assert!(String::from_utf8_lossy(&git_changed.stdout).contains("\"modified_files\":1"));
    assert!(String::from_utf8_lossy(&git_changed.stdout).contains("\"untracked_files\":0"));

    fs::write(dir.path().join("new-file"), "x").unwrap();
    let refreshed = run(bin, dir.path(), cache.path(), &args);
    status(&refreshed, "cache miss");
    assert!(String::from_utf8_lossy(&refreshed.stdout).contains("\"untracked_files\":1"));
    fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nname='one'\nversion='0.2.0'\n",
    )
    .unwrap();
    status(&run(bin, dir.path(), cache.path(), &args), "cache miss");
}

#[test]
fn auinit_primes_plain_cache() {
    let dir = tempdir().unwrap();
    let cache = tempdir().unwrap();
    let result = run(env!("CARGO_BIN_EXE_auinit"), dir.path(), cache.path(), &[]);
    assert!(result.status.success());
    assert!(dir.path().join(".au.toml").exists());
    status(
        &run(
            env!("CARGO_BIN_EXE_auls"),
            dir.path(),
            cache.path(),
            &["--cache-status"],
        ),
        "cache hit",
    );
}
