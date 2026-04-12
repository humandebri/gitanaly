// tests/cli_flow.rs
// どこで: CLIに近いユースケースの統合テスト。
// 何を: build/listで使う共通解析と既定値の挙動を確認する。
// なぜ: 主要ユースケースの退行を防ぐため。
use std::fs;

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

    let analysis =
        analyze_repository(dir.path(), &AnalysisOptions::new(false, Vec::new())).expect("analysis");
    let markdown = render_markdown(&analysis);

    let listed_paths: Vec<&str> = analysis
        .included_files
        .iter()
        .map(|file| file.relative_path.as_str())
        .collect();

    assert_eq!(listed_paths, vec!["alpha.txt", "beta.txt"]);
    assert!(markdown.contains("## alpha.txt"));
    assert!(markdown.contains("## beta.txt"));
    assert!(!markdown.contains("## ignored.txt"));
}

#[test]
fn default_output_path_is_repo_dump_md() {
    assert_eq!(default_output_path().to_string_lossy(), "repo_dump.md");
}
