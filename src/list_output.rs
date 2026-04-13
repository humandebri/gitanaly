// src/list_output.rs
// どこで: list サブコマンド専用の表示整形層。
// 何を: 人向けツリー表示と機械向けJSON表示を組み立てる。
// なぜ: list の出力仕様を run ロジックから分離し、テストしやすく保つため。
use std::collections::BTreeMap;

use serde::Serialize;

use crate::error::AppError;
use crate::model::RepositoryAnalysis;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct JsonIncludedFile {
    path: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct JsonExcludedFile {
    path: String,
    reason: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct JsonListOutput {
    target: String,
    included_count: usize,
    excluded_count: usize,
    included_files: Vec<JsonIncludedFile>,
    excluded_files: Vec<JsonExcludedFile>,
}

#[derive(Debug, Default)]
struct TreeNode {
    children: BTreeMap<String, TreeNode>,
    is_dir: bool,
    reason: Option<String>,
}

pub fn render_text(analysis: &RepositoryAnalysis, verbose: bool) -> String {
    let mut lines = Vec::new();
    lines.push("Included Files".to_string());
    lines.extend(render_tree(
        &analysis
            .included_files
            .iter()
            .map(|file| (file.relative_path.as_str(), None))
            .collect::<Vec<_>>(),
    ));
    lines.push(String::new());
    lines.push("Excluded Files".to_string());
    lines.extend(render_tree(
        &analysis
            .excluded_files
            .iter()
            .map(|file| {
                let reason = if verbose {
                    Some(file.reason.label())
                } else {
                    None
                };
                (file.relative_path.as_str(), reason)
            })
            .collect::<Vec<_>>(),
    ));
    lines.push(String::new());
    lines.push("Summary".to_string());
    lines.push(format!("target: {}", analysis.root.display()));
    lines.push(format!("included: {}", analysis.included_files.len()));
    lines.push(format!("excluded: {}", analysis.excluded_files.len()));
    lines.push(String::new());
    lines.join("\n")
}

pub fn render_json(analysis: &RepositoryAnalysis) -> Result<String, AppError> {
    let output = JsonListOutput {
        target: analysis.root.display().to_string(),
        included_count: analysis.included_files.len(),
        excluded_count: analysis.excluded_files.len(),
        included_files: analysis
            .included_files
            .iter()
            .map(|file| JsonIncludedFile {
                path: file.relative_path.clone(),
            })
            .collect(),
        excluded_files: analysis
            .excluded_files
            .iter()
            .map(|file| JsonExcludedFile {
                path: file.relative_path.clone(),
                reason: file.reason.label().to_string(),
            })
            .collect(),
    };
    serde_json::to_string_pretty(&output).map_err(AppError::JsonSerialize)
}

fn render_tree(entries: &[(&str, Option<&str>)]) -> Vec<String> {
    if entries.is_empty() {
        return vec!["(none)".to_string()];
    }

    let mut root = TreeNode::default();
    for (path, reason) in entries {
        insert_path(&mut root, path, *reason);
    }

    let mut lines = Vec::new();
    render_node(&root, 0, &mut lines);
    lines
}

fn insert_path(root: &mut TreeNode, path: &str, reason: Option<&str>) {
    let trimmed = path.trim_end_matches('/');
    let mut current = root;
    for segment in trimmed.split('/').filter(|segment| !segment.is_empty()) {
        current = current.children.entry(segment.to_string()).or_default();
    }
    current.is_dir = path.ends_with('/');
    current.reason = reason.map(str::to_string);
}

fn render_node(node: &TreeNode, depth: usize, lines: &mut Vec<String>) {
    for (name, child) in &node.children {
        let indent = "  ".repeat(depth);
        let mut line = format!("{indent}{name}");
        if child.is_dir || !child.children.is_empty() {
            line.push('/');
        }
        if let Some(reason) = &child.reason {
            line.push_str(&format!(" [{reason}]"));
        }
        lines.push(line);
        render_node(child, depth + 1, lines);
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use chrono::Local;

    use super::{render_json, render_text};
    use crate::model::{ExcludedFile, ExclusionReason, IncludedFile, RepositoryAnalysis};

    #[test]
    fn renders_text_as_tree() {
        let analysis = RepositoryAnalysis {
            root: PathBuf::from("/tmp/example"),
            generated_at: Local::now(),
            included_files: vec![
                IncludedFile {
                    relative_path: "frontend/src/main.rs".to_string(),
                    language: "rust",
                    content: "fn main() {}\n".to_string(),
                },
                IncludedFile {
                    relative_path: "frontend/src/lib.rs".to_string(),
                    language: "rust",
                    content: String::new(),
                },
            ],
            excluded_files: vec![ExcludedFile {
                relative_path: "target/".to_string(),
                reason: ExclusionReason::ExcludedDir,
            }],
        };

        let text = render_text(&analysis, true);

        assert!(text.contains("frontend/"));
        assert!(text.contains("  src/"));
        assert!(text.contains("    main.rs"));
        assert!(text.contains("target/ [excluded_dir]"));
    }

    #[test]
    fn renders_json_payload() {
        let analysis = RepositoryAnalysis {
            root: PathBuf::from("/tmp/example"),
            generated_at: Local::now(),
            included_files: vec![IncludedFile {
                relative_path: "src/main.rs".to_string(),
                language: "rust",
                content: String::new(),
            }],
            excluded_files: vec![ExcludedFile {
                relative_path: ".env".to_string(),
                reason: ExclusionReason::EnvFile,
            }],
        };

        let json = render_json(&analysis).expect("json");

        assert!(json.contains("\"included_files\""));
        assert!(json.contains("\"path\": \"src/main.rs\""));
        assert!(json.contains("\"reason\": \"env_file\""));
    }
}
