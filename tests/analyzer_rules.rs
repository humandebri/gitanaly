// tests/analyzer_rules.rs
// どこで: 解析ルールの統合テスト。
// 何を: .gitignore、binary、hidden、並び順の判定を確認する。
// なぜ: 主要な除外ルールの退行を防ぐため。
use std::fs;
use std::path::PathBuf;

use gitanaly::analyzer::{AnalysisOptions, analyze_repository};
use gitanaly::model::ExclusionReason;
use tempfile::tempdir;

fn options(include_hidden: bool, exclude_dirs: &[&str]) -> AnalysisOptions {
    AnalysisOptions::from_cli(
        include_hidden,
        &exclude_dirs.iter().map(PathBuf::from).collect::<Vec<_>>(),
        &Vec::<PathBuf>::new(),
        None,
    )
    .expect("valid options")
}

fn options_with_extensions(
    include_hidden: bool,
    exclude_dirs: &[&str],
    extensions: Option<&str>,
) -> AnalysisOptions {
    AnalysisOptions::from_cli(
        include_hidden,
        &exclude_dirs.iter().map(PathBuf::from).collect::<Vec<_>>(),
        &Vec::<PathBuf>::new(),
        extensions,
    )
    .expect("valid options")
}

#[test]
fn ignores_gitignored_files_and_lists_reason() {
    let dir = tempdir().expect("tempdir");
    fs::write(dir.path().join(".gitignore"), "ignored.txt\n").expect("gitignore");
    fs::write(dir.path().join("visible.txt"), "hello\n").expect("visible");
    fs::write(dir.path().join("ignored.txt"), "secret\n").expect("ignored");

    let analysis = analyze_repository(dir.path(), &options(false, &[])).expect("analysis");

    assert_eq!(analysis.included_files.len(), 1);
    assert_eq!(analysis.included_files[0].relative_path, "visible.txt");
    assert!(
        analysis
            .excluded_files
            .iter()
            .any(|file| file.relative_path == "ignored.txt"
                && file.reason == ExclusionReason::GitIgnored)
    );
}

#[test]
fn excludes_binary_files() {
    let dir = tempdir().expect("tempdir");
    fs::write(dir.path().join("binary.bin"), [0_u8, 159, 146, 150]).expect("binary");

    let analysis = analyze_repository(dir.path(), &options(false, &[])).expect("analysis");

    assert!(
        analysis.excluded_files.iter().any(
            |file| file.relative_path == "binary.bin" && file.reason == ExclusionReason::Binary
        )
    );
}

#[test]
fn handles_hidden_files_based_on_flag() {
    let dir = tempdir().expect("tempdir");
    fs::write(dir.path().join(".hidden.txt"), "TOKEN=test\n").expect("hidden");

    let without_hidden = analyze_repository(dir.path(), &options(false, &[])).expect("analysis");
    assert!(
        without_hidden
            .excluded_files
            .iter()
            .any(|file| file.relative_path == ".hidden.txt"
                && file.reason == ExclusionReason::Hidden)
    );

    let with_hidden = analyze_repository(dir.path(), &options(true, &[])).expect("analysis");
    assert!(
        with_hidden
            .included_files
            .iter()
            .any(|file| file.relative_path == ".hidden.txt")
    );
}

#[test]
fn always_excludes_env_files_even_when_hidden_are_enabled() {
    let dir = tempdir().expect("tempdir");
    fs::write(dir.path().join(".env"), "SECRET=1\n").expect("env");
    fs::write(dir.path().join(".env.local"), "SECRET=2\n").expect("env local");

    let analysis = analyze_repository(dir.path(), &options(true, &[])).expect("analysis");

    assert!(
        analysis
            .excluded_files
            .iter()
            .any(|file| file.relative_path == ".env" && file.reason == ExclusionReason::EnvFile)
    );
    assert!(
        analysis
            .excluded_files
            .iter()
            .any(|file| file.relative_path == ".env.local"
                && file.reason == ExclusionReason::EnvFile)
    );
    assert!(
        analysis
            .included_files
            .iter()
            .all(|file| file.relative_path != ".env" && file.relative_path != ".env.local")
    );
}

#[test]
fn keeps_output_sorted_by_relative_path() {
    let dir = tempdir().expect("tempdir");
    fs::write(dir.path().join("b.txt"), "b\n").expect("b");
    fs::write(dir.path().join("a.txt"), "a\n").expect("a");

    let analysis = analyze_repository(dir.path(), &options(false, &[])).expect("analysis");
    let paths: Vec<&str> = analysis
        .included_files
        .iter()
        .map(|file| file.relative_path.as_str())
        .collect();

    assert_eq!(paths, vec!["a.txt", "b.txt"]);
}

#[test]
fn excludes_requested_root_directory_only() {
    let dir = tempdir().expect("tempdir");
    fs::create_dir_all(dir.path().join("dist")).expect("root dist");
    fs::create_dir_all(dir.path().join("foo/dist")).expect("nested dist");
    fs::write(dir.path().join("dist/root.txt"), "root\n").expect("root file");
    fs::write(dir.path().join("foo/dist/nested.txt"), "nested\n").expect("nested file");

    let analysis = analyze_repository(dir.path(), &options(false, &["dist"])).expect("analysis");

    assert!(
        analysis.excluded_files.iter().any(
            |file| file.relative_path == "dist/" && file.reason == ExclusionReason::ExcludedDir
        )
    );
    assert!(
        analysis
            .included_files
            .iter()
            .any(|file| file.relative_path == "foo/dist/nested.txt")
    );
    assert!(
        analysis
            .included_files
            .iter()
            .all(|file| file.relative_path != "dist/root.txt")
    );
}

#[test]
fn excludes_requested_nested_directory_by_exact_relative_path() {
    let dir = tempdir().expect("tempdir");
    fs::create_dir_all(dir.path().join("apps/web/dist")).expect("nested dist");
    fs::write(
        dir.path().join("apps/web/dist/app.js"),
        "console.log('x');\n",
    )
    .expect("app");

    let analysis =
        analyze_repository(dir.path(), &options(false, &["apps/web/dist"])).expect("analysis");

    assert!(
        analysis
            .excluded_files
            .iter()
            .any(|file| file.relative_path == "apps/web/dist/"
                && file.reason == ExclusionReason::ExcludedDir)
    );
    assert!(
        analysis
            .included_files
            .iter()
            .all(|file| file.relative_path != "apps/web/dist/app.js")
    );
}

#[test]
fn rejects_parent_directory_reference_in_exclude_dir() {
    let dir = tempdir().expect("tempdir");
    fs::write(dir.path().join("visible.txt"), "hello\n").expect("visible");

    let error = AnalysisOptions::from_cli(
        false,
        &[PathBuf::from("../dist")],
        &Vec::<PathBuf>::new(),
        None,
    )
    .expect_err("error");
    assert_eq!(
        error.to_string(),
        "exclude dir must be a relative directory path: ../dist"
    );
}

#[test]
fn rejects_invalid_exclude_dir_from_public_constructor() {
    let dir = tempdir().expect("tempdir");
    fs::write(dir.path().join("visible.txt"), "hello\n").expect("visible");

    let options = AnalysisOptions::new(false, vec!["../dist".to_string()]);
    let error = analyze_repository(dir.path(), &options).expect_err("error");
    assert_eq!(
        error.to_string(),
        "exclude dir must be a relative directory path: ../dist"
    );
}

#[test]
fn rejects_normalized_parent_directory_reference_in_exclude_dir() {
    let error = AnalysisOptions::from_cli(
        false,
        &[PathBuf::from("foo/../bar")],
        &Vec::<PathBuf>::new(),
        None,
    )
    .expect_err("error");
    assert_eq!(
        error.to_string(),
        "exclude dir must be a relative directory path: foo/../bar"
    );
}

#[test]
fn normalizes_duplicate_separator_and_trailing_slash_in_exclude_dir() {
    let dir = tempdir().expect("tempdir");
    fs::create_dir_all(dir.path().join("apps/web/dist")).expect("nested dist");
    fs::write(dir.path().join("apps/web/dist/app.js"), "x\n").expect("app");

    let analysis =
        analyze_repository(dir.path(), &options(false, &["apps//web/dist/"])).expect("analysis");

    assert!(
        analysis
            .excluded_files
            .iter()
            .any(|file| file.relative_path == "apps/web/dist/"
                && file.reason == ExclusionReason::ExcludedDir)
    );
}

#[test]
fn filters_by_extensions_and_excludes_others() {
    let dir = tempdir().expect("tempdir");
    fs::write(dir.path().join("main.rs"), "fn main() {}\n").expect("rs");
    fs::write(dir.path().join("README.md"), "# title\n").expect("md");
    fs::write(dir.path().join("config.toml"), "key = 1\n").expect("toml");

    let analysis = analyze_repository(
        dir.path(),
        &options_with_extensions(false, &[], Some("rs,md")),
    )
    .expect("analysis");

    assert!(
        analysis
            .included_files
            .iter()
            .any(|file| file.relative_path == "main.rs")
    );
    assert!(
        analysis
            .included_files
            .iter()
            .any(|file| file.relative_path == "README.md")
    );
    assert!(
        analysis
            .excluded_files
            .iter()
            .any(|file| file.relative_path == "config.toml"
                && file.reason == ExclusionReason::ExtensionFiltered)
    );
}

#[test]
fn filters_extension_case_insensitively_and_accepts_dotted_input() {
    let dir = tempdir().expect("tempdir");
    fs::write(dir.path().join("README.MD"), "# title\n").expect("md");

    let analysis = analyze_repository(
        dir.path(),
        &options_with_extensions(false, &[], Some(".md")),
    )
    .expect("analysis");

    assert!(
        analysis
            .included_files
            .iter()
            .any(|file| file.relative_path == "README.MD")
    );
}

#[test]
fn excludes_extensionless_files_when_extensions_are_set() {
    let dir = tempdir().expect("tempdir");
    fs::write(dir.path().join("Makefile"), "all:\n\ttrue\n").expect("makefile");

    let analysis = analyze_repository(
        dir.path(),
        &options_with_extensions(false, &[], Some("rs,md")),
    )
    .expect("analysis");

    assert!(
        analysis
            .excluded_files
            .iter()
            .any(|file| file.relative_path == "Makefile"
                && file.reason == ExclusionReason::ExtensionFiltered)
    );
}

#[test]
fn rejects_empty_extension_entries() {
    let error = AnalysisOptions::from_cli(false, &[], &Vec::<PathBuf>::new(), Some("rs,,md"))
        .expect_err("error");
    assert_eq!(
        error.to_string(),
        "extensions must be a comma-separated list of non-empty values: rs,,md"
    );
}
