// src/analyzer.rs
// どこで: リポジトリ走査とファイル分類ロジック。
// 何を: .gitignore・hidden・バイナリ判定を適用し、収録/除外を決める。
// なぜ: CLI表示とMarkdown生成で同じ解析結果を再利用するため。
use std::fs;
use std::path::{Path, PathBuf};

use chrono::Local;
use ignore::gitignore::Gitignore;

use crate::config::{GIT_DIRECTORY_NAME, GITIGNORE_FILE_NAME, language_from_extension};
use crate::error::AppError;
use crate::model::{ExcludedFile, ExclusionReason, IncludedFile, RepositoryAnalysis};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalysisOptions {
    pub include_hidden: bool,
    pub exclude_dirs: Vec<String>,
}

impl AnalysisOptions {
    pub fn new(include_hidden: bool, exclude_dirs: Vec<String>) -> Self {
        Self {
            include_hidden,
            exclude_dirs,
        }
    }
}

#[derive(Debug, Clone)]
struct CandidateFile {
    absolute_path: PathBuf,
    relative_path: String,
    is_hidden: bool,
    is_symlink: bool,
}

#[derive(Debug)]
struct GitignoreMatcher {
    root: PathBuf,
    matcher: Gitignore,
}

pub fn analyze_repository(
    root: &Path,
    options: &AnalysisOptions,
) -> Result<RepositoryAnalysis, AppError> {
    let root = fs::canonicalize(root).map_err(|_| AppError::InvalidTarget(root.to_path_buf()))?;
    if !root.is_dir() {
        return Err(AppError::InvalidTarget(root));
    }

    let excluded_directories = normalize_exclude_dirs(&options.exclude_dirs)?;
    let mut candidates = Vec::new();
    let mut excluded_files = Vec::new();
    let mut gitignore_files = Vec::new();
    collect_candidates(
        &root,
        &root,
        &excluded_directories,
        &mut candidates,
        &mut excluded_files,
        &mut gitignore_files,
    )?;

    let gitignore_matchers = build_gitignore_matchers(&gitignore_files);
    candidates.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));

    let mut included_files = Vec::new();
    for candidate in candidates {
        if candidate.is_hidden && !options.include_hidden {
            excluded_files.push(ExcludedFile {
                relative_path: candidate.relative_path,
                reason: ExclusionReason::Hidden,
            });
            continue;
        }

        if is_gitignored(&candidate.absolute_path, &gitignore_matchers) {
            excluded_files.push(ExcludedFile {
                relative_path: candidate.relative_path,
                reason: ExclusionReason::GitIgnored,
            });
            continue;
        }

        if candidate.is_symlink {
            excluded_files.push(ExcludedFile {
                relative_path: candidate.relative_path,
                reason: ExclusionReason::SymlinkUnsupported,
            });
            continue;
        }

        match read_included_file(&candidate.absolute_path) {
            Ok(Some(content)) => {
                let language = language_from_extension(
                    candidate
                        .absolute_path
                        .extension()
                        .and_then(std::ffi::OsStr::to_str),
                );
                included_files.push(IncludedFile {
                    relative_path: candidate.relative_path,
                    language,
                    content,
                });
            }
            Ok(None) => {
                excluded_files.push(ExcludedFile {
                    relative_path: candidate.relative_path,
                    reason: ExclusionReason::Binary,
                });
            }
            Err(AppError::ReadFile { source, .. })
                if source.kind() == std::io::ErrorKind::InvalidData =>
            {
                excluded_files.push(ExcludedFile {
                    relative_path: candidate.relative_path,
                    reason: ExclusionReason::InvalidUtf8,
                });
            }
            Err(AppError::ReadFile { .. }) => {
                excluded_files.push(ExcludedFile {
                    relative_path: candidate.relative_path,
                    reason: ExclusionReason::IoError,
                });
            }
            Err(error) => return Err(error),
        }
    }

    excluded_files.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));

    Ok(RepositoryAnalysis {
        root,
        generated_at: Local::now(),
        included_files,
        excluded_files,
    })
}

fn collect_candidates(
    root: &Path,
    current: &Path,
    excluded_directories: &[String],
    candidates: &mut Vec<CandidateFile>,
    excluded_files: &mut Vec<ExcludedFile>,
    gitignore_files: &mut Vec<PathBuf>,
) -> Result<(), AppError> {
    let entries = fs::read_dir(current).map_err(|source| AppError::ReadDirectory {
        path: current.to_path_buf(),
        source,
    })?;

    for entry in entries {
        let entry = entry.map_err(|source| AppError::ReadDirectory {
            path: current.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path).map_err(|source| AppError::ReadFile {
            path: path.clone(),
            source,
        })?;
        let file_type = metadata.file_type();
        let relative_path = to_relative_string(root, &path)?;

        if file_type.is_dir() && entry.file_name() == GIT_DIRECTORY_NAME {
            excluded_files.push(ExcludedFile {
                relative_path: format!("{relative_path}/"),
                reason: ExclusionReason::GitDirectory,
            });
            continue;
        }

        if file_type.is_dir() {
            if excluded_directories.contains(&relative_path) {
                excluded_files.push(ExcludedFile {
                    relative_path: format!("{relative_path}/"),
                    reason: ExclusionReason::ExcludedDir,
                });
                continue;
            }
            collect_candidates(
                root,
                &path,
                excluded_directories,
                candidates,
                excluded_files,
                gitignore_files,
            )?;
            continue;
        }

        if path.file_name().and_then(std::ffi::OsStr::to_str) == Some(GITIGNORE_FILE_NAME) {
            gitignore_files.push(path.clone());
        }

        candidates.push(CandidateFile {
            absolute_path: path,
            relative_path,
            is_hidden: is_hidden_path(root, &entry.path())?,
            is_symlink: file_type.is_symlink(),
        });
    }

    Ok(())
}

fn build_gitignore_matchers(gitignore_files: &[PathBuf]) -> Vec<GitignoreMatcher> {
    let mut files = gitignore_files.to_vec();
    files.sort_by_key(|path| path.components().count());

    files
        .into_iter()
        .map(|path| {
            let root = path
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| PathBuf::from("."));
            let matcher = Gitignore::new(&path).0;
            GitignoreMatcher { root, matcher }
        })
        .collect()
}

fn is_gitignored(path: &Path, matchers: &[GitignoreMatcher]) -> bool {
    let mut ignored = false;

    for matcher in matchers {
        if !path.starts_with(&matcher.root) {
            continue;
        }

        let matched = matcher.matcher.matched_path_or_any_parents(path, false);
        if matched.is_ignore() {
            ignored = true;
        } else if matched.is_whitelist() {
            ignored = false;
        }
    }

    ignored
}

fn read_included_file(path: &Path) -> Result<Option<String>, AppError> {
    let bytes = fs::read(path).map_err(|source| AppError::ReadFile {
        path: path.to_path_buf(),
        source,
    })?;
    if bytes.contains(&0) {
        return Ok(None);
    }

    String::from_utf8(bytes)
        .map(Some)
        .map_err(|error| AppError::ReadFile {
            path: path.to_path_buf(),
            source: std::io::Error::new(std::io::ErrorKind::InvalidData, error),
        })
}

fn is_hidden_path(root: &Path, path: &Path) -> Result<bool, AppError> {
    let relative = path.strip_prefix(root).map_err(|_| AppError::StripPrefix {
        path: path.to_path_buf(),
        root: root.to_path_buf(),
    })?;

    Ok(relative.components().any(|component| {
        component
            .as_os_str()
            .to_str()
            .map(|name| name.starts_with('.') && name != "." && name != "..")
            .unwrap_or(false)
    }))
}

fn to_relative_string(root: &Path, path: &Path) -> Result<String, AppError> {
    let relative = path.strip_prefix(root).map_err(|_| AppError::StripPrefix {
        path: path.to_path_buf(),
        root: root.to_path_buf(),
    })?;
    Ok(relative.to_string_lossy().replace('\\', "/"))
}

fn normalize_exclude_dirs(exclude_dirs: &[String]) -> Result<Vec<String>, AppError> {
    let mut normalized = Vec::new();
    for exclude_dir in exclude_dirs {
        let path = Path::new(exclude_dir);
        if path.is_absolute() {
            return Err(AppError::InvalidExcludeDir(path.to_path_buf()));
        }

        let mut value = exclude_dir.replace('\\', "/");
        while value.ends_with('/') {
            value.pop();
        }

        if value.is_empty() || value == "." {
            return Err(AppError::InvalidExcludeDir(path.to_path_buf()));
        }

        normalized.push(value);
    }
    normalized.sort();
    normalized.dedup();
    Ok(normalized)
}
