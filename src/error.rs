// src/error.rs
// どこで: アプリケーション全体のエラー定義。
// 何を: I/Oと入力検証をユーザー向けに整形して返す。
// なぜ: 失敗理由を短く一貫した形で扱うため。
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::path::PathBuf;

#[derive(Debug)]
pub enum AppError {
    InvalidTarget(PathBuf),
    InvalidExcludeDir(PathBuf),
    InvalidExcludeFile(PathBuf),
    InvalidExtensions(String),
    JsonSerialize(serde_json::Error),
    ReadDirectory {
        path: PathBuf,
        source: std::io::Error,
    },
    ReadFile {
        path: PathBuf,
        source: std::io::Error,
    },
    WriteOutput {
        path: PathBuf,
        source: std::io::Error,
    },
    StripPrefix {
        path: PathBuf,
        root: PathBuf,
    },
}

impl Display for AppError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidTarget(path) => write!(f, "target is not a directory: {}", path.display()),
            Self::InvalidExcludeDir(path) => {
                write!(
                    f,
                    "exclude dir must be a relative directory path: {}",
                    path.display()
                )
            }
            Self::InvalidExcludeFile(path) => {
                write!(
                    f,
                    "exclude file must be a relative file path: {}",
                    path.display()
                )
            }
            Self::InvalidExtensions(value) => {
                write!(
                    f,
                    "extensions must be a comma-separated list of non-empty values: {value}"
                )
            }
            Self::JsonSerialize(source) => {
                write!(f, "failed to serialize json output: {source}")
            }
            Self::ReadDirectory { path, source } => {
                write!(f, "failed to read directory {}: {source}", path.display())
            }
            Self::ReadFile { path, source } => {
                write!(f, "failed to read file {}: {source}", path.display())
            }
            Self::WriteOutput { path, source } => {
                write!(f, "failed to write output {}: {source}", path.display())
            }
            Self::StripPrefix { path, root } => {
                write!(
                    f,
                    "failed to relativize {} from {}",
                    path.display(),
                    root.display()
                )
            }
        }
    }
}

impl Error for AppError {}
