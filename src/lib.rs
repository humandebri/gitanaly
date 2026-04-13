// src/lib.rs
// どこで: アプリケーション全体の公開API。
// 何を: CLI実行と各モジュールの接続点を提供する。
// なぜ: mainから切り離して、機能単位でテストしやすくするため。
pub mod analyzer;
pub mod cli;
pub mod config;
pub mod error;
pub mod list_output;
pub mod markdown;
pub mod model;

use std::fs;
use std::path::{Component, Path, PathBuf};

use analyzer::{AnalysisOptions, analyze_repository, normalize_exclude_files};
use cli::{Cli, Commands, ListFormat};
use error::AppError;
use list_output::{render_json as render_list_json, render_text as render_list_text};
use markdown::render_markdown;

pub fn run(cli: Cli) -> Result<(), AppError> {
    match cli.command {
        Commands::Build(args) => run_build(args),
        Commands::List(args) => run_list(args),
    }
}

fn run_build(args: cli::BuildArgs) -> Result<(), AppError> {
    let target = args.target_ref().clone();
    let verbose = args.verbose();
    let excluded_files = collect_excluded_files(args.exclude_files(), args.exclude_file_from())?;
    let mut options = AnalysisOptions::from_cli(
        args.include_hidden(),
        args.exclude_dirs(),
        args.exclude_files(),
        args.extensions(),
    )?;
    let output = args.output.unwrap_or_else(default_output_path);
    options = options.with_excluded_files(excluded_files);
    options = options.with_generated_files(output_relative_to_target(&target, &output)?);
    let analysis = analyze_repository(&target, &options)?;
    let markdown = render_markdown(&analysis);
    fs::write(&output, markdown).map_err(|source| AppError::WriteOutput {
        path: output.clone(),
        source,
    })?;

    println!("target: {}", analysis.root.display());
    println!("included: {}", analysis.included_files.len());
    println!("excluded: {}", analysis.excluded_files.len());
    println!("output: {}", output.display());

    if verbose {
        for excluded in &analysis.excluded_files {
            println!(
                "excluded [{}] {}",
                excluded.reason.label(),
                excluded.relative_path
            );
        }
    }

    Ok(())
}

fn run_list(args: cli::ListArgs) -> Result<(), AppError> {
    let options = AnalysisOptions::from_cli(
        args.include_hidden(),
        args.exclude_dirs(),
        args.exclude_files(),
        args.extensions(),
    )?;
    let options = options.with_excluded_files(collect_excluded_files(
        args.exclude_files(),
        args.exclude_file_from(),
    )?);
    let analysis = analyze_repository(args.target_ref(), &options)?;

    match args.format() {
        ListFormat::Text => print!("{}", render_list_text(&analysis, args.verbose())),
        ListFormat::Json => println!("{}", render_list_json(&analysis)?),
    }

    Ok(())
}

pub fn default_output_path() -> PathBuf {
    PathBuf::from(config::DEFAULT_OUTPUT_FILE)
}

fn output_relative_to_target(target: &Path, output: &Path) -> Result<Vec<String>, AppError> {
    let root =
        fs::canonicalize(target).map_err(|_| AppError::InvalidTarget(target.to_path_buf()))?;
    if !root.is_dir() {
        return Err(AppError::InvalidTarget(root));
    }

    let current_dir = std::env::current_dir().map_err(|source| AppError::ReadDirectory {
        path: PathBuf::from("."),
        source,
    })?;
    let canonical_current_dir =
        fs::canonicalize(&current_dir).unwrap_or_else(|_| normalize_absolute_path(&current_dir));
    let unresolved_output = if output.is_absolute() {
        output.to_path_buf()
    } else {
        canonical_current_dir.join(output)
    };
    let output_parent = unresolved_output.parent().unwrap_or_else(|| Path::new("."));
    let canonical_parent =
        fs::canonicalize(output_parent).unwrap_or_else(|_| normalize_absolute_path(output_parent));
    let output_name = unresolved_output
        .file_name()
        .ok_or_else(|| AppError::WriteOutput {
            path: unresolved_output.clone(),
            source: std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "output path has no file name",
            ),
        })?;
    let output_absolute = canonical_parent.join(output_name);

    if let Ok(relative) = output_absolute.strip_prefix(&root) {
        let relative_path = relative.to_string_lossy().replace('\\', "/");
        if !relative_path.is_empty() {
            return Ok(vec![relative_path]);
        }
    }

    Ok(Vec::new())
}

fn collect_excluded_files(
    exclude_files: &[PathBuf],
    exclude_file_from: &[PathBuf],
) -> Result<Vec<String>, AppError> {
    let mut combined = exclude_files.to_vec();
    for list_path in exclude_file_from {
        for value in load_excluded_file_list(list_path)? {
            combined.push(PathBuf::from(value));
        }
    }
    normalize_exclude_files(&combined)
}

fn load_excluded_file_list(path: &Path) -> Result<Vec<String>, AppError> {
    let content = fs::read_to_string(path).map_err(|source| AppError::ReadFile {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(ToOwned::to_owned)
        .collect())
}

fn normalize_absolute_path(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();

    for component in path.components() {
        match component {
            Component::Prefix(prefix) => normalized.push(prefix.as_os_str()),
            Component::RootDir => normalized.push(Path::new("/")),
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            Component::Normal(part) => normalized.push(part),
        }
    }

    normalized
}
