// tests/list_output.rs
// どこで: list の表示仕様に対する統合テスト。
// 何を: ツリー表示、JSON出力、個別ファイル除外のCLI挙動を確認する。
// なぜ: 「一覧を見る → 除外する」を支える入出力仕様の退行を防ぐため。
use std::fs;
use std::process::Command;

use tempfile::tempdir;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_gitanaly")
}

#[test]
fn list_renders_tree_by_default() {
    let dir = tempdir().expect("tempdir");
    fs::create_dir_all(dir.path().join("frontend/src/contexts")).expect("dirs");
    fs::write(
        dir.path().join("frontend/src/contexts/auth.rs"),
        "pub fn x() {}\n",
    )
    .expect("file");

    let output = Command::new(binary())
        .args(["list", "."])
        .current_dir(dir.path())
        .output()
        .expect("list");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("utf8");

    assert!(stdout.contains("frontend/"));
    assert!(stdout.contains("  src/"));
    assert!(stdout.contains("    contexts/"));
    assert!(stdout.contains("      auth.rs"));
}

#[test]
fn list_outputs_json() {
    let dir = tempdir().expect("tempdir");
    fs::write(dir.path().join("alpha.txt"), "alpha\n").expect("alpha");
    fs::write(dir.path().join(".env"), "SECRET=1\n").expect("env");

    let output = Command::new(binary())
        .args(["list", ".", "--format", "json"])
        .current_dir(dir.path())
        .output()
        .expect("list json");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("utf8");

    assert!(stdout.contains("\"included_files\""));
    assert!(stdout.contains("\"path\": \"alpha.txt\""));
    assert!(stdout.contains("\"reason\": \"env_file\""));
}

#[test]
fn list_excludes_file_by_relative_path() {
    let dir = tempdir().expect("tempdir");
    fs::create_dir_all(dir.path().join("frontend/src")).expect("dirs");
    fs::write(dir.path().join("frontend/src/keep.rs"), "keep\n").expect("keep");
    fs::write(dir.path().join("frontend/src/drop.rs"), "drop\n").expect("drop");

    let output = Command::new(binary())
        .args([
            "list",
            ".",
            "--verbose",
            "--exclude-file",
            "frontend/src/drop.rs",
        ])
        .current_dir(dir.path())
        .output()
        .expect("list exclude file");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("utf8");

    assert!(stdout.contains("keep.rs"));
    assert!(stdout.contains("drop.rs [excluded_file]"));
}

#[test]
fn exclude_file_from_ignores_comments_and_blank_lines() {
    let dir = tempdir().expect("tempdir");
    fs::create_dir_all(dir.path().join("frontend/src")).expect("dirs");
    fs::write(dir.path().join("frontend/src/drop.rs"), "drop\n").expect("drop");
    fs::write(
        dir.path().join("exclude.txt"),
        "# comment\n\nfrontend/src/drop.rs\n",
    )
    .expect("exclude list");

    let output = Command::new(binary())
        .args([
            "list",
            ".",
            "--verbose",
            "--exclude-file-from",
            "exclude.txt",
        ])
        .current_dir(dir.path())
        .output()
        .expect("list exclude file from");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("utf8");

    assert!(stdout.contains("drop.rs [excluded_file]"));
}

#[test]
fn reject_invalid_exclude_file_path() {
    let dir = tempdir().expect("tempdir");
    fs::write(dir.path().join("alpha.txt"), "alpha\n").expect("alpha");

    let output = Command::new(binary())
        .args(["list", ".", "--exclude-file", "../alpha.txt"])
        .current_dir(dir.path())
        .output()
        .expect("invalid exclude file");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("utf8");
    assert!(stderr.contains("exclude file must be a relative file path"));
}

#[test]
fn build_honors_exclude_file_and_exclude_file_from() {
    let dir = tempdir().expect("tempdir");
    fs::create_dir_all(dir.path().join("frontend/src")).expect("dirs");
    fs::write(dir.path().join("frontend/src/keep.rs"), "keep\n").expect("keep");
    fs::write(dir.path().join("frontend/src/drop.rs"), "drop\n").expect("drop");
    fs::write(dir.path().join("exclude.txt"), "frontend/src/drop.rs\n").expect("exclude list");

    let status = Command::new(binary())
        .args([
            "build",
            ".",
            "--exclude-file",
            "frontend/src/drop.rs",
            "--exclude-file-from",
            "exclude.txt",
            "-o",
            "repo_dump.md",
        ])
        .current_dir(dir.path())
        .status()
        .expect("build");
    assert!(status.success());

    let output = fs::read_to_string(dir.path().join("repo_dump.md")).expect("dump");
    assert!(output.contains("## Repository Structure"));
    assert!(output.contains("```text"));
    assert!(output.contains("frontend/"));
    assert!(output.contains("src/"));
    assert!(output.contains("### frontend/src/keep.rs"));
    assert!(output.contains("1 | keep"));
    assert!(!output.contains("### frontend/src/drop.rs"));
    assert!(output.contains("- `frontend/src/drop.rs` (excluded_file)"));
}
