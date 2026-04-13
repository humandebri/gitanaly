// tests/help_output.rs
// どこで: CLIヘルプ文言の統合テスト。
// 何を: `.env` 常時除外の説明が各helpに含まれることを確認する。
// なぜ: READMEとCLIの説明がずれないようにするため。
use std::process::Command;

fn output(args: &[&str]) -> String {
    let binary = env!("CARGO_BIN_EXE_gitanaly");
    let result = Command::new(binary).args(args).output().expect("run help");
    String::from_utf8(result.stdout).expect("utf8 stdout")
}

#[test]
fn top_level_help_mentions_env_exclusion() {
    let stdout = output(&["--help"]);
    assert!(stdout.contains(".env"));
}

#[test]
fn subcommand_help_mentions_env_exclusion() {
    let build_help = output(&["build", "--help"]);
    let list_help = output(&["list", "--help"]);

    assert!(build_help.contains(".env"));
    assert!(list_help.contains(".env"));
    assert!(build_help.contains("--exclude-file"));
    assert!(build_help.contains("--exclude-file-from"));
    assert!(list_help.contains("--format"));
}
