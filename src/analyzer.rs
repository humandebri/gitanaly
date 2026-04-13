// src/analyzer.rs
// どこで: リポジトリ走査とファイル分類ロジック。
// 何を: ignore crateベースで走査し、除外ルールと本文対象を判定する。
// なぜ: オプション正規化と走査責務を1か所に集約するため。
use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::Local;
use ignore::gitignore::Gitignore;
use ignore::{DirEntry, WalkBuilder};

use crate::config::{GIT_DIRECTORY_NAME, GITIGNORE_FILE_NAME, language_from_extension};
use crate::error::AppError;
use crate::model::{ExcludedFile, ExclusionReason, IncludedFile, RepositoryAnalysis};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalysisOptions {
    pub include_hidden: bool,
    exclude_dirs: Vec<String>,
    exclude_files: Vec<String>,
    generated_files: Vec<String>,
    extensions: Option<HashSet<String>>,
}

impl AnalysisOptions {
    pub fn new(include_hidden: bool, exclude_dirs: Vec<String>) -> Self {
        Self {
            include_hidden,
            exclude_dirs,
            exclude_files: Vec::new(),
            generated_files: Vec::new(),
            extensions: None,
        }
    }

    pub fn from_cli(
        include_hidden: bool,
        exclude_dirs: &[PathBuf],
        exclude_files: &[PathBuf],
        extensions: Option<&str>,
    ) -> Result<Self, AppError> {
        Ok(
            Self::new(include_hidden, normalize_exclude_dirs(exclude_dirs)?)
                .with_excluded_files(normalize_exclude_files(exclude_files)?)
                .with_extensions(normalize_extensions(extensions)?),
        )
    }

    fn excluded_files(&self) -> HashSet<&str> {
        self.exclude_files.iter().map(String::as_str).collect()
    }

    fn generated_files(&self) -> HashSet<&str> {
        self.generated_files.iter().map(String::as_str).collect()
    }

    pub fn with_excluded_files(mut self, exclude_files: Vec<String>) -> Self {
        self.exclude_files = exclude_files;
        self
    }

    pub fn with_generated_files(mut self, generated_files: Vec<String>) -> Self {
        self.generated_files = generated_files;
        self
    }

    pub fn with_extensions(mut self, extensions: Option<HashSet<String>>) -> Self {
        self.extensions = extensions;
        self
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

    let validated_exclude_dirs = normalize_exclude_dir_strings(&options.exclude_dirs)?;
    let excluded_directories = validated_exclude_dirs
        .iter()
        .map(String::as_str)
        .collect::<HashSet<_>>();
    let excluded_files_set = options.excluded_files();
    let generated_files_set = options.generated_files();
    let mut candidates = Vec::new();
    let mut gitignore_files = Vec::new();
    let excluded_files = Arc::new(Mutex::new(Vec::new()));
    collect_candidates(
        &root,
        &excluded_directories,
        &mut candidates,
        &mut gitignore_files,
        &excluded_files,
    )?;
    candidates.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    let gitignore_matchers = build_gitignore_matchers(&gitignore_files);

    let mut included_files = Vec::new();
    let mut excluded_files = excluded_files
        .lock()
        .expect("excluded_files mutex poisoned")
        .clone();
    for candidate in candidates {
        if is_env_file(&candidate.absolute_path) {
            excluded_files.push(ExcludedFile {
                relative_path: candidate.relative_path,
                reason: ExclusionReason::EnvFile,
            });
            continue;
        }

        if excluded_files_set.contains(candidate.relative_path.as_str()) {
            excluded_files.push(ExcludedFile {
                relative_path: candidate.relative_path,
                reason: ExclusionReason::ExcludedFile,
            });
            continue;
        }

        if generated_files_set.contains(candidate.relative_path.as_str()) {
            excluded_files.push(ExcludedFile {
                relative_path: candidate.relative_path,
                reason: ExclusionReason::GeneratedOutput,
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

        if candidate.is_hidden && !options.include_hidden {
            excluded_files.push(ExcludedFile {
                relative_path: candidate.relative_path,
                reason: ExclusionReason::Hidden,
            });
            continue;
        }

        if !matches_extension_filter(&candidate.absolute_path, options.extensions.as_ref()) {
            excluded_files.push(ExcludedFile {
                relative_path: candidate.relative_path,
                reason: ExclusionReason::ExtensionFiltered,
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
    excluded_directories: &HashSet<&str>,
    candidates: &mut Vec<CandidateFile>,
    gitignore_files: &mut Vec<PathBuf>,
    excluded_files: &Arc<Mutex<Vec<ExcludedFile>>>,
) -> Result<(), AppError> {
    let root_for_filter = root.to_path_buf();
    let excluded_for_filter = excluded_directories
        .iter()
        .map(|value| (*value).to_string())
        .collect::<HashSet<_>>();
    let excluded_records = Arc::clone(excluded_files);
    let mut builder = WalkBuilder::new(root);
    builder.hidden(false);
    builder.ignore(false);
    builder.git_ignore(false);
    builder.git_global(false);
    builder.git_exclude(false);
    builder.filter_entry(move |entry| {
        should_descend(
            &root_for_filter,
            entry,
            &excluded_for_filter,
            &excluded_records,
        )
    });

    for result in builder.build() {
        let entry = result.map_err(|error| AppError::ReadDirectory {
            path: root.to_path_buf(),
            source: std::io::Error::other(error),
        })?;
        if entry.depth() == 0 || entry.file_type().is_none() {
            continue;
        }

        let file_type = entry.file_type().expect("checked above");
        if file_type.is_dir() {
            continue;
        }

        let path = entry.into_path();
        if path.file_name().and_then(std::ffi::OsStr::to_str) == Some(GITIGNORE_FILE_NAME) {
            gitignore_files.push(path.clone());
        }
        let relative_path = to_relative_string(root, &path)?;
        candidates.push(CandidateFile {
            absolute_path: path.clone(),
            relative_path,
            is_hidden: is_hidden_path(root, &path)?,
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

fn should_descend(
    root: &Path,
    entry: &DirEntry,
    excluded_directories: &HashSet<String>,
    excluded_files: &Arc<Mutex<Vec<ExcludedFile>>>,
) -> bool {
    if entry.depth() == 0 || entry.file_type().is_none() {
        return true;
    }

    let file_type = entry.file_type().expect("checked above");
    if !file_type.is_dir() {
        return true;
    }

    let Ok(relative_path) = to_relative_string(root, entry.path()) else {
        return false;
    };

    if entry.file_name() == GIT_DIRECTORY_NAME {
        excluded_files
            .lock()
            .expect("excluded_files mutex poisoned")
            .push(ExcludedFile {
                relative_path: format!("{relative_path}/"),
                reason: ExclusionReason::GitDirectory,
            });
        return false;
    }

    if excluded_directories.contains(&relative_path) {
        excluded_files
            .lock()
            .expect("excluded_files mutex poisoned")
            .push(ExcludedFile {
                relative_path: format!("{relative_path}/"),
                reason: ExclusionReason::ExcludedDir,
            });
        return false;
    }

    true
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

fn normalize_exclude_dirs(exclude_dirs: &[PathBuf]) -> Result<Vec<String>, AppError> {
    let exclude_dir_strings = exclude_dirs
        .iter()
        .map(|path| path.to_string_lossy().to_string())
        .collect::<Vec<_>>();
    normalize_exclude_dir_strings(&exclude_dir_strings)
}

pub fn normalize_exclude_files(exclude_files: &[PathBuf]) -> Result<Vec<String>, AppError> {
    let exclude_file_strings = exclude_files
        .iter()
        .map(|path| path.to_string_lossy().to_string())
        .collect::<Vec<_>>();
    normalize_exclude_file_strings(&exclude_file_strings)
}

fn normalize_exclude_dir_strings(exclude_dirs: &[String]) -> Result<Vec<String>, AppError> {
    let mut normalized = Vec::new();
    for exclude_dir in exclude_dirs {
        normalized.push(normalize_relative_dir(Path::new(exclude_dir))?);
    }
    normalized.sort();
    normalized.dedup();
    Ok(normalized)
}

fn normalize_exclude_file_strings(exclude_files: &[String]) -> Result<Vec<String>, AppError> {
    let mut normalized = Vec::new();
    for exclude_file in exclude_files {
        normalized.push(normalize_relative_file(Path::new(exclude_file))?);
    }
    normalized.sort();
    normalized.dedup();
    Ok(normalized)
}

fn normalize_relative_dir(path: &Path) -> Result<String, AppError> {
    let mut normalized = Vec::new();

    for component in path.components() {
        match component {
            Component::Normal(part) => normalized.push(part.to_string_lossy().to_string()),
            Component::CurDir
            | Component::ParentDir
            | Component::RootDir
            | Component::Prefix(_) => {
                return Err(AppError::InvalidExcludeDir(path.to_path_buf()));
            }
        }
    }

    if normalized.is_empty() {
        return Err(AppError::InvalidExcludeDir(path.to_path_buf()));
    }

    Ok(normalized.join("/"))
}

fn normalize_relative_file(path: &Path) -> Result<String, AppError> {
    let mut normalized = Vec::new();

    for component in path.components() {
        match component {
            Component::Normal(part) => normalized.push(part.to_string_lossy().to_string()),
            Component::CurDir
            | Component::ParentDir
            | Component::RootDir
            | Component::Prefix(_) => {
                return Err(AppError::InvalidExcludeFile(path.to_path_buf()));
            }
        }
    }

    if normalized.is_empty() || path.to_string_lossy().ends_with('/') {
        return Err(AppError::InvalidExcludeFile(path.to_path_buf()));
    }

    Ok(normalized.join("/"))
}

fn is_env_file(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(std::ffi::OsStr::to_str) else {
        return false;
    };
    name == ".env" || name.starts_with(".env.")
}

fn normalize_extensions(extensions: Option<&str>) -> Result<Option<HashSet<String>>, AppError> {
    let Some(raw) = extensions else {
        return Ok(None);
    };

    let mut normalized = HashSet::new();
    for part in raw.split(',') {
        let value = part.trim();
        if value.is_empty() {
            return Err(AppError::InvalidExtensions(raw.to_string()));
        }

        let normalized_value = value.trim_start_matches('.').to_ascii_lowercase();
        if normalized_value.is_empty() {
            return Err(AppError::InvalidExtensions(raw.to_string()));
        }
        normalized.insert(normalized_value);
    }

    Ok(Some(normalized))
}

fn matches_extension_filter(path: &Path, extensions: Option<&HashSet<String>>) -> bool {
    let Some(extensions) = extensions else {
        return true;
    };

    let Some(extension) = path.extension().and_then(std::ffi::OsStr::to_str) else {
        return false;
    };

    extensions.contains(&extension.to_ascii_lowercase())
}
