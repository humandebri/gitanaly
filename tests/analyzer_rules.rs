// tests/analyzer_rules.rs
// どこで: 解析ルールの統合テスト。
// 何を: .gitignore、binary、hidden、並び順の判定を確認する。
// なぜ: 主要な除外ルールの退行を防ぐため。
use std::fs;

use gitanaly::analyzer::{AnalysisOptions, analyze_repository};
use gitanaly::model::ExclusionReason;
use tempfile::tempdir;

fn options(include_hidden: bool, exclude_dirs: &[&str]) -> AnalysisOptions {
    AnalysisOptions::new(
        include_hidden,
        exclude_dirs.iter().map(|value| value.to_string()).collect(),
    )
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
    fs::write(dir.path().join(".env"), "TOKEN=test\n").expect("hidden");

    let without_hidden = analyze_repository(dir.path(), &options(false, &[])).expect("analysis");
    assert!(
        without_hidden
            .excluded_files
            .iter()
            .any(|file| file.relative_path == ".env" && file.reason == ExclusionReason::Hidden)
    );

    let with_hidden = analyze_repository(dir.path(), &options(true, &[])).expect("analysis");
    assert!(
        with_hidden
            .included_files
            .iter()
            .any(|file| file.relative_path == ".env")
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
