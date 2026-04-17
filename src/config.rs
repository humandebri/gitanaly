// src/config.rs
// どこで: 実行時の既定値と軽量な判定テーブル。
// 何を: 出力ファイル名や言語推定テーブルを提供する。
// なぜ: マジックナンバーや散在する文字列を避けるため。
pub const DEFAULT_OUTPUT_FILE: &str = "repo_dump.md";
pub const ESTIMATED_TOKEN_CHARS_PER_TOKEN: usize = 4;
pub const GITIGNORE_FILE_NAME: &str = ".gitignore";
pub const GIT_DIRECTORY_NAME: &str = ".git";

pub fn language_from_extension(extension: Option<&str>) -> &'static str {
    match extension.unwrap_or_default() {
        "c" | "h" => "c",
        "cc" | "cpp" | "cxx" | "hpp" => "cpp",
        "css" => "css",
        "go" => "go",
        "html" => "html",
        "java" => "java",
        "js" | "mjs" | "cjs" => "javascript",
        "json" => "json",
        "kt" => "kotlin",
        "md" => "markdown",
        "php" => "php",
        "py" => "python",
        "rb" => "ruby",
        "rs" => "rust",
        "sh" | "bash" | "zsh" => "bash",
        "sql" => "sql",
        "toml" => "toml",
        "ts" => "typescript",
        "tsx" => "tsx",
        "txt" => "text",
        "xml" => "xml",
        "yaml" | "yml" => "yaml",
        _ => "text",
    }
}
