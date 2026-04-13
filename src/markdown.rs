// src/markdown.rs
// どこで: 解析結果をMarkdownへ整形する層。
// 何を: サマリ、目次、本文、除外一覧を順序固定で出力する。
// なぜ: 表示フォーマットを走査ロジックから独立させるため。
use crate::model::RepositoryAnalysis;

pub fn render_markdown(analysis: &RepositoryAnalysis) -> String {
    let mut lines = Vec::new();

    lines.push("# Repository Dump".to_string());
    lines.push(String::new());
    lines.push("## Summary".to_string());
    lines.push(String::new());
    lines.push(format!("- Target Root: `{}`", analysis.root.display()));
    lines.push(format!(
        "- Included Files: {}",
        analysis.included_files.len()
    ));
    lines.push(format!(
        "- Excluded Files: {}",
        analysis.excluded_files.len()
    ));
    lines.push(format!(
        "- Generated At: {}",
        analysis.generated_at.to_rfc3339()
    ));
    lines.push(String::new());
    lines.push("## Table of Contents".to_string());
    lines.push(String::new());

    if analysis.included_files.is_empty() {
        lines.push("- (empty)".to_string());
    } else {
        for file in &analysis.included_files {
            lines.push(format!("- `{}`", file.relative_path));
        }
    }

    lines.push(String::new());
    lines.push("## Files".to_string());
    lines.push(String::new());

    if analysis.included_files.is_empty() {
        lines.push("_No included files._".to_string());
        lines.push(String::new());
    } else {
        for file in &analysis.included_files {
            let fence = code_fence_for(&file.content);
            lines.push(format!("## {}", file.relative_path));
            lines.push(String::new());
            lines.push(format!("{fence}{}", file.language));
            lines.push(file.content.clone());
            if !file.content.ends_with('\n') {
                lines.push(String::new());
            }
            lines.push(fence);
            lines.push(String::new());
        }
    }

    lines.push("## Excluded Files".to_string());
    lines.push(String::new());
    if analysis.excluded_files.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for file in &analysis.excluded_files {
            lines.push(format!(
                "- `{}` ({})",
                file.relative_path,
                file.reason.label()
            ));
        }
    }

    lines.push(String::new());
    lines.join("\n")
}

fn code_fence_for(content: &str) -> String {
    let mut max_run = 0_usize;
    let mut current_run = 0_usize;

    for ch in content.chars() {
        if ch == '`' {
            current_run += 1;
            max_run = max_run.max(current_run);
        } else {
            current_run = 0;
        }
    }

    "`".repeat(max_run.max(2) + 1)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use chrono::Local;

    use super::render_markdown;
    use crate::model::{ExcludedFile, ExclusionReason, IncludedFile, RepositoryAnalysis};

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
        assert!(markdown.contains("## Table of Contents"));
        assert!(markdown.contains("- (empty)"));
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

        assert!(markdown.contains("## src/main.rs"));
        assert!(markdown.contains("```rust"));
        assert!(markdown.contains("- `secret.bin` (binary)"));
    }

    #[test]
    fn uses_longer_fence_when_content_contains_backticks() {
        let analysis = RepositoryAnalysis {
            root: PathBuf::from("/tmp/example"),
            generated_at: Local::now(),
            included_files: vec![IncludedFile {
                relative_path: "README.md".to_string(),
                language: "markdown",
                content: "```\nbody\n```\n".to_string(),
            }],
            excluded_files: Vec::new(),
        };

        let markdown = render_markdown(&analysis);

        assert!(markdown.contains("````markdown"));
        assert!(markdown.contains("\n````\n\n## Excluded Files"));
    }
}
