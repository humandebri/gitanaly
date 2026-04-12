// src/lib.rs
// どこで: アプリケーション全体の公開API。
// 何を: CLI実行と各モジュールの接続点を提供する。
// なぜ: mainから切り離して、機能単位でテストしやすくするため。
pub mod analyzer;
pub mod cli;
pub mod config;
pub mod error;
pub mod markdown;
pub mod model;

use std::fs;
use std::path::PathBuf;

use analyzer::{AnalysisOptions, analyze_repository};
use cli::{Cli, Commands};
use error::AppError;
use markdown::render_markdown;

pub fn run(cli: Cli) -> Result<(), AppError> {
    match cli.command {
        Commands::Build(args) => run_build(args),
        Commands::List(args) => run_list(args),
    }
}

fn run_build(args: cli::BuildArgs) -> Result<(), AppError> {
    let options = AnalysisOptions::new(
        args.include_hidden(),
        normalize_exclude_dirs(args.exclude_dirs())?,
    );
    let analysis = analyze_repository(args.target_ref(), &options)?;
    let markdown = render_markdown(&analysis);
    let verbose = args.verbose();
    let output = args.output.unwrap_or_else(default_output_path);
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
    let options = AnalysisOptions::new(
        args.include_hidden(),
        normalize_exclude_dirs(args.exclude_dirs())?,
    );
    let analysis = analyze_repository(args.target_ref(), &options)?;

    println!("Included Files");
    for included in &analysis.included_files {
        println!("{}", included.relative_path);
    }

    println!();
    println!("Excluded Files");
    if args.verbose() {
        for excluded in &analysis.excluded_files {
            println!("[{}] {}", excluded.reason.label(), excluded.relative_path);
        }
    } else {
        for excluded in &analysis.excluded_files {
            println!("{}", excluded.relative_path);
        }
    }

    println!();
    println!("Summary");
    println!("target: {}", analysis.root.display());
    println!("included: {}", analysis.included_files.len());
    println!("excluded: {}", analysis.excluded_files.len());

    Ok(())
}

pub fn default_output_path() -> PathBuf {
    PathBuf::from(config::DEFAULT_OUTPUT_FILE)
}

fn normalize_exclude_dirs(paths: &[PathBuf]) -> Result<Vec<String>, AppError> {
    let mut normalized = Vec::new();

    for path in paths {
        if path.is_absolute() {
            return Err(AppError::InvalidExcludeDir(path.clone()));
        }

        let mut value = path.to_string_lossy().replace('\\', "/");
        while value.ends_with('/') {
            value.pop();
        }

        if value.is_empty() || value == "." {
            return Err(AppError::InvalidExcludeDir(path.clone()));
        }

        normalized.push(value);
    }

    Ok(normalized)
}
