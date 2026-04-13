// src/model.rs
// どこで: 解析結果のドメインモデル。
// 何を: 収録ファイルと除外ファイルの構造を表現する。
// なぜ: 解析と出力を疎結合に保つため。
use std::path::PathBuf;

use chrono::{DateTime, Local};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncludedFile {
    pub relative_path: String,
    pub language: &'static str,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExcludedFile {
    pub relative_path: String,
    pub reason: ExclusionReason,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryAnalysis {
    pub root: PathBuf,
    pub generated_at: DateTime<Local>,
    pub included_files: Vec<IncludedFile>,
    pub excluded_files: Vec<ExcludedFile>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExclusionReason {
    ExcludedDir,
    ExcludedFile,
    ExtensionFiltered,
    EnvFile,
    GeneratedOutput,
    GitIgnored,
    Hidden,
    GitDirectory,
    Binary,
    InvalidUtf8,
    SymlinkUnsupported,
    IoError,
}

impl ExclusionReason {
    pub fn label(&self) -> &'static str {
        match self {
            Self::ExcludedDir => "excluded_dir",
            Self::ExcludedFile => "excluded_file",
            Self::ExtensionFiltered => "extension_filtered",
            Self::EnvFile => "env_file",
            Self::GeneratedOutput => "generated_output",
            Self::GitIgnored => "gitignored",
            Self::Hidden => "hidden",
            Self::GitDirectory => "git",
            Self::Binary => "binary",
            Self::InvalidUtf8 => "invalid_utf8",
            Self::SymlinkUnsupported => "symlink_unsupported",
            Self::IoError => "io_error",
        }
    }
}
