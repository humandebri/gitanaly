// src/markdown.rs
// どこで: 解析結果をMarkdownへ整形する層。
// 何を: サマリ、目次、本文、除外一覧を順序固定で出力する。
// なぜ: 表示フォーマットを走査ロジックから独立させるため。
use std::collections::BTreeMap;

use crate::model::RepositoryAnalysis;

#[derive(Debug, Default)]
struct TreeNode {
    children: BTreeMap<String, TreeNode>,
    is_dir: bool,
    token_count: usize,
}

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
        "- Estimated Tokens: {}",
        total_estimated_tokens(analysis)
    ));
    lines.push(format!(
        "- Generated At: {}",
        analysis.generated_at.to_rfc3339()
    ));
    lines.push(String::new());

    lines.push("## Repository Structure".to_string());
    lines.push(String::new());
    lines.extend(render_structure_tree(analysis));
    lines.push(String::new());

    lines.push("## Files".to_string());
    lines.push(String::new());

    if analysis.included_files.is_empty() {
        lines.push("_No included files._".to_string());
        lines.push(String::new());
    } else {
        for file in &analysis.included_files {
            lines.push(format!("## {}", file.relative_path));
            lines.push(String::new());
            lines.push(format!("/{}:", file.relative_path));
            lines.push(
                "--------------------------------------------------------------------------------"
                    .to_string(),
            );

            if file.content.is_empty() {
                lines.push("(empty file)".to_string());
            } else {
                for (idx, content_line) in file.content.lines().enumerate() {
                    lines.push(format!("{:>4} | {}", idx + 1, content_line));
                }

                if file.content.ends_with('\n') {
                    lines.push(format!("{:>4} | ", file.content.lines().count() + 1));
                }
            }

            lines.push(String::new());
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

fn total_estimated_tokens(analysis: &RepositoryAnalysis) -> usize {
    analysis
        .included_files
        .iter()
        .map(|file| estimate_tokens(&file.content))
        .sum()
}

fn estimate_tokens(content: &str) -> usize {
    content.chars().count().div_ceil(4)
}

fn render_structure_tree(analysis: &RepositoryAnalysis) -> Vec<String> {
    if analysis.included_files.is_empty() {
        return vec!["(empty)".to_string()];
    }

    let mut root = TreeNode::default();
    for file in &analysis.included_files {
        insert_file(
            &mut root,
            &file.relative_path,
            estimate_tokens(&file.content),
        );
    }

    let mut lines = Vec::new();
    let child_count = root.children.len();

    for (index, (name, child)) in root.children.iter().enumerate() {
        let is_last = index + 1 == child_count;
        render_tree_node(name, child, "", is_last, &mut lines);
    }

    lines
}

fn insert_file(root: &mut TreeNode, path: &str, tokens: usize) {
    let mut current = root;
    current.token_count += tokens;

    let mut segments = path.split('/').peekable();
    while let Some(segment) = segments.next() {
        let is_last = segments.peek().is_none();
        current = current.children.entry(segment.to_string()).or_default();
        current.token_count += tokens;
        if !is_last {
            current.is_dir = true;
        }
    }
}

fn render_tree_node(
    name: &str,
    node: &TreeNode,
    prefix: &str,
    is_last: bool,
    lines: &mut Vec<String>,
) {
    let branch = if is_last { "└── " } else { "├── " };
    let mut line = format!("{prefix}{branch}{name}");

    if node.is_dir {
        line.push('/');
        line.push_str(&format!(" ({} tokens)", node.token_count));
    }

    lines.push(line);

    if node.children.is_empty() {
        return;
    }

    let next_prefix = if is_last {
        format!("{prefix}    ")
    } else {
        format!("{prefix}│   ")
    };

    let child_count = node.children.len();
    for (index, (child_name, child_node)) in node.children.iter().enumerate() {
        let child_is_last = index + 1 == child_count;
        render_tree_node(child_name, child_node, &next_prefix, child_is_last, lines);
    }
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
        assert!(markdown.contains("## Repository Structure"));
        assert!(markdown.contains("(empty)"));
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
            markdown.contains("├── src/ (4 tokens)") || markdown.contains("└── src/ (4 tokens)")
        );
        assert!(markdown.contains("/src/main.rs:"));
        assert!(markdown.contains("   1 | fn main() {}"));
        assert!(markdown.contains("- `secret.bin` (binary)"));
    }

    #[test]
    fn renders_explicit_marker_for_empty_file() {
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

        assert!(markdown.contains("/README.md:"));
        assert!(markdown.contains("(empty file)"));
    }
}
