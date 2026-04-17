// tests/cli_flow.rs
// どこで: CLIに近いユースケースの統合テスト。
// 何を: build/listで使う共通解析と既定値の挙動を確認する。
// なぜ: 主要ユースケースの退行を防ぐため。
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use gitanaly::analyzer::{AnalysisOptions, analyze_repository};
use gitanaly::default_output_path;
use gitanaly::markdown::render_markdown;
use tempfile::tempdir;

#[test]
fn build_and_list_share_the_same_included_set() {
    let dir = tempdir().expect("tempdir");
    fs::write(dir.path().join("alpha.txt"), "alpha\n").expect("alpha");
    fs::write(dir.path().join("beta.txt"), "beta\n").expect("beta");
    fs::write(dir.path().join(".gitignore"), "ignored.txt\n").expect("gitignore");
    fs::write(dir.path().join("ignored.txt"), "ignored\n").expect("ignored");

    let analysis = analyze_repository(
        dir.path(),
        &AnalysisOptions::from_cli(false, &Vec::<PathBuf>::new(), &Vec::<PathBuf>::new(), None)
            .expect("options"),
    )
    .expect("analysis");
    let markdown = render_markdown(&analysis);

    let listed_paths: Vec<&str> = analysis
        .included_files
        .iter()
        .map(|file| file.relative_path.as_str())
        .collect();

    assert_eq!(listed_paths, vec!["alpha.txt", "beta.txt"]);
    assert!(markdown.contains("### alpha.txt"));
    assert!(markdown.contains("### beta.txt"));
    assert!(!markdown.contains("### ignored.txt"));
    assert!(markdown.contains("## Repository Structure"));
}

#[test]
fn default_output_path_is_repo_dump_md() {
    assert_eq!(default_output_path().to_string_lossy(), "repo_dump.md");
}

#[test]
fn build_excludes_generated_output_inside_target_directory() {
    let dir = tempdir().expect("tempdir");
    fs::write(dir.path().join("alpha.txt"), "alpha\n").expect("alpha");

    let first = Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--manifest-path",
            "/Users/0xhude/Desktop/MyCLI/gitanaly/Cargo.toml",
            "--",
            "build",
            ".",
        ])
        .current_dir(dir.path())
        .status()
        .expect("first build");
    assert!(first.success());

    let second = Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--manifest-path",
            "/Users/0xhude/Desktop/MyCLI/gitanaly/Cargo.toml",
            "--",
            "build",
            ".",
        ])
        .current_dir(dir.path())
        .status()
        .expect("second build");
    assert!(second.success());

    let output = fs::read_to_string(dir.path().join("repo_dump.md")).expect("output");
    assert!(output.contains("- `repo_dump.md` (generated_output)"));
    assert!(!output.contains("### repo_dump.md"));
}

#[test]
fn build_excludes_nested_generated_output_inside_target_directory() {
    let dir = tempdir().expect("tempdir");
    fs::create_dir_all(dir.path().join("nested")).expect("nested");
    fs::write(dir.path().join("alpha.txt"), "alpha\n").expect("alpha");

    let first = Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--manifest-path",
            "/Users/0xhude/Desktop/MyCLI/gitanaly/Cargo.toml",
            "--",
            "build",
            ".",
            "-o",
            "nested/out.md",
        ])
        .current_dir(dir.path())
        .status()
        .expect("first build");
    assert!(first.success());

    let second = Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--manifest-path",
            "/Users/0xhude/Desktop/MyCLI/gitanaly/Cargo.toml",
            "--",
            "build",
            ".",
            "-o",
            "nested/out.md",
        ])
        .current_dir(dir.path())
        .status()
        .expect("second build");
    assert!(second.success());

    let output = fs::read_to_string(dir.path().join("nested/out.md")).expect("output");
    assert!(output.contains("- `nested/out.md` (generated_output)"));
    assert!(!output.contains("### nested/out.md"));
}

#[cfg(unix)]
#[test]
fn build_excludes_generated_output_when_absolute_output_uses_symlinked_cwd() {
    use std::os::unix::fs::symlink;

    let dir = tempdir().expect("tempdir");
    let real_repo = dir.path().join("real");
    let link_repo = dir.path().join("link");
    fs::create_dir_all(&real_repo).expect("real repo");
    symlink(&real_repo, &link_repo).expect("symlink");
    fs::write(real_repo.join("alpha.txt"), "alpha\n").expect("alpha");

    let output_path = link_repo.join("repo_dump.md");
    let output_arg = output_path.to_string_lossy().to_string();

    let first = Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--manifest-path",
            "/Users/0xhude/Desktop/MyCLI/gitanaly/Cargo.toml",
            "--",
            "build",
            ".",
            "-o",
            &output_arg,
        ])
        .current_dir(&link_repo)
        .status()
        .expect("first build");
    assert!(first.success());

    let second = Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--manifest-path",
            "/Users/0xhude/Desktop/MyCLI/gitanaly/Cargo.toml",
            "--",
            "build",
            ".",
            "-o",
            &output_arg,
        ])
        .current_dir(&link_repo)
        .status()
        .expect("second build");
    assert!(second.success());

    let output = fs::read_to_string(real_repo.join("repo_dump.md")).expect("output");
    assert!(output.contains("- `repo_dump.md` (generated_output)"));
    assert!(!output.contains("### repo_dump.md"));
}
