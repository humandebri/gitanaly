// tests/markdown_output.rs
// どこで: Markdown ダンプ出力の統合テスト。
// 何を: tree block、本文 block、token 見積り、空ファイル出力を確認する。
// なぜ: GFM 崩れと行番号ずれの退行を防ぐため。
use std::path::PathBuf;

use chrono::Local;
use gitanaly::markdown::render_markdown;
use gitanaly::model::{ExcludedFile, ExclusionReason, IncludedFile, RepositoryAnalysis};

#[test]
fn renders_empty_repository_sections() {
    let analysis = RepositoryAnalysis {
        root: PathBuf::from("/tmp/example"),
        generated_at: Local::now(),
        included_files: Vec::new(),
        excluded_files: Vec::new(),
    };

    let markdown = render_markdown(&analysis);

    assert!(markdown.contains("## Summary"));
    assert!(markdown.contains("## Repository Structure"));
    assert!(markdown.contains("```text\n(empty)\n```"));
    assert!(markdown.contains("_No included files._"));
    assert!(markdown.contains("- (none)"));
}

#[test]
fn renders_file_sections_and_exclusions() {
    let analysis = RepositoryAnalysis {
        root: PathBuf::from("/tmp/example"),
        generated_at: Local::now(),
        included_files: vec![IncludedFile {
            relative_path: "src/main.rs".to_string(),
            language: "rust",
            content: "fn main() {}\n".to_string(),
        }],
        excluded_files: vec![ExcludedFile {
            relative_path: "secret.bin".to_string(),
            reason: ExclusionReason::Binary,
        }],
    };

    let markdown = render_markdown(&analysis);

    assert!(
        markdown.contains("```text\n└── src/ (4 tokens)\n    └── main.rs\n```")
            || markdown.contains("```text\n├── src/ (4 tokens)\n│   └── main.rs\n```")
    );
    assert!(markdown.contains("### src/main.rs"));
    assert!(markdown.contains("```rust\n1 | fn main() {}\n```"));
    assert!(markdown.contains("- `secret.bin` (binary)"));
}

#[test]
fn renders_empty_code_block_for_empty_file() {
    let analysis = RepositoryAnalysis {
        root: PathBuf::from("/tmp/example"),
        generated_at: Local::now(),
        included_files: vec![IncludedFile {
            relative_path: "README.md".to_string(),
            language: "markdown",
            content: String::new(),
        }],
        excluded_files: Vec::new(),
    };

    let markdown = render_markdown(&analysis);

    assert!(markdown.contains("### README.md"));
    assert!(markdown.contains("```markdown\n\n```"));
}

#[test]
fn trailing_newline_does_not_add_fake_eof_line() {
    let analysis = RepositoryAnalysis {
        root: PathBuf::from("/tmp/example"),
        generated_at: Local::now(),
        included_files: vec![IncludedFile {
            relative_path: "src/main.rs".to_string(),
            language: "rust",
            content: "fn main() {}\n".to_string(),
        }],
        excluded_files: Vec::new(),
    };

    let markdown = render_markdown(&analysis);

    assert!(markdown.contains("1 | fn main() {}"));
    assert!(!markdown.contains("2 | "));
}

#[test]
fn summary_estimates_tokens_for_entire_dump() {
    let analysis = RepositoryAnalysis {
        root: PathBuf::from("/tmp/example"),
        generated_at: Local::now(),
        included_files: vec![
            IncludedFile {
                relative_path: "a.txt".to_string(),
                language: "text",
                content: "a\n".to_string(),
            },
            IncludedFile {
                relative_path: "b.txt".to_string(),
                language: "text",
                content: "b\n".to_string(),
            },
        ],
        excluded_files: vec![ExcludedFile {
            relative_path: "secret.bin".to_string(),
            reason: ExclusionReason::Binary,
        }],
    };

    let markdown = render_markdown(&analysis);
    let estimated_line = markdown
        .lines()
        .find(|line| line.starts_with("- Estimated Tokens: "))
        .expect("estimated tokens");
    let estimated_tokens = estimated_line
        .trim_start_matches("- Estimated Tokens: ")
        .parse::<usize>()
        .expect("usize");

    assert!(estimated_tokens > 0);
    assert!(estimated_tokens > "a\nb\n".chars().count().div_ceil(4));
    assert!(markdown.contains("## Repository Structure"));
    assert!(markdown.contains("## Excluded Files"));
}
