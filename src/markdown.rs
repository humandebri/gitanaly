// src/markdown.rs
// どこで: 解析結果をMarkdownへ整形する層。
// 何を: サマリ、tree、本文、除外一覧をGFMで崩れない block 構文へ整形する。
// なぜ: Markdown解釈ずれと行番号ずれを防ぎつつ、branch の意図を維持するため。
use std::collections::BTreeMap;

use crate::config::ESTIMATED_TOKEN_CHARS_PER_TOKEN;
use crate::model::RepositoryAnalysis;

#[derive(Debug, Default)]
struct TreeNode {
    children: BTreeMap<String, TreeNode>,
    is_dir: bool,
    token_count: usize,
}

pub fn render_markdown(analysis: &RepositoryAnalysis) -> String {
    let mut estimated_tokens = 0_usize;

    loop {
        let markdown = render_markdown_with_tokens(analysis, estimated_tokens);
        let recalculated = estimate_tokens(&markdown);
        if recalculated == estimated_tokens {
            return markdown;
        }
        estimated_tokens = recalculated;
    }
}

fn render_markdown_with_tokens(analysis: &RepositoryAnalysis, estimated_tokens: usize) -> String {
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
    lines.push(format!("- Estimated Tokens: {estimated_tokens}"));
    lines.push(format!(
        "- Generated At: {}",
        analysis.generated_at.to_rfc3339()
    ));
    lines.push(String::new());

    lines.push("## Repository Structure".to_string());
    lines.push(String::new());
    lines.push("```text".to_string());
    lines.extend(render_structure_tree(analysis));
    lines.push("```".to_string());
    lines.push(String::new());

    lines.push("## Files".to_string());
    lines.push(String::new());

    if analysis.included_files.is_empty() {
        lines.push("_No included files._".to_string());
        lines.push(String::new());
    } else {
        for file in &analysis.included_files {
            let numbered_content = render_numbered_content(&file.content);
            let fence = code_fence_for(&numbered_content);
            lines.push(format!("### {}", file.relative_path));
            lines.push(String::new());
            lines.push(format!("{fence}{}", file.language));
            lines.push(numbered_content);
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

fn estimate_tokens(content: &str) -> usize {
    let char_count = content.chars().count();
    if char_count == 0 {
        return 0;
    }
    char_count.div_ceil(ESTIMATED_TOKEN_CHARS_PER_TOKEN)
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

fn render_numbered_content(content: &str) -> String {
    let numbered_lines = numbered_lines(content);
    if numbered_lines.is_empty() {
        return String::new();
    }
    numbered_lines.join("\n")
}

fn numbered_lines(content: &str) -> Vec<String> {
    let raw_lines = content.lines().collect::<Vec<_>>();
    if raw_lines.is_empty() {
        return Vec::new();
    }

    let width = raw_lines.len().to_string().len();
    raw_lines
        .iter()
        .enumerate()
        .map(|(index, line)| format!("{:>width$} | {}", index + 1, line, width = width))
        .collect()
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
