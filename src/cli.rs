// src/cli.rs
// どこで: コマンドライン引数の定義。
// 何を: build/list サブコマンドと共通オプションを表現する。
// なぜ: 引数の仕様を1か所で明確に管理するため。
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

const TOP_LEVEL_EXAMPLES: &str = "Examples:\n  gitanaly list .\n  gitanaly build . -o repo_dump.md\n  gitanaly build . --exclude-dir target --exclude-dir node_modules";
const BUILD_EXAMPLES: &str = "Examples:\n  gitanaly build .\n  gitanaly build . -o repo_dump.md\n  gitanaly build . --include-hidden --exclude-dir target --exclude-dir node_modules";
const LIST_EXAMPLES: &str = "Examples:\n  gitanaly list .\n  gitanaly list . --verbose\n  gitanaly list . --exclude-dir dist";

#[derive(Debug, Parser)]
#[command(name = "gitanaly")]
#[command(version)]
#[command(propagate_version = true)]
#[command(about = "`.gitignore` を尊重しながらローカルリポジトリを1つのMarkdownにまとめるCLI")]
#[command(after_help = TOP_LEVEL_EXAMPLES)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// 対象ファイルを1つのMarkdownへ出力する
    Build(BuildArgs),
    /// 対象ファイルと除外ファイルを一覧表示する
    List(ListArgs),
}

#[derive(Debug, Clone, Args)]
pub struct SharedArgs {
    /// 走査対象のルートフォルダ
    pub target: PathBuf,

    /// hidden fileを収録対象に含める
    #[arg(long)]
    pub include_hidden: bool,

    /// 対象ルートからの相対パス完全一致で除外するフォルダ。複数回指定可能
    #[arg(long, value_name = "RELATIVE_PATH")]
    pub exclude_dir: Vec<PathBuf>,

    /// 詳細ログを表示する
    #[arg(long)]
    pub verbose: bool,
}

#[derive(Debug, Clone, Args)]
#[command(
    about = "指定フォルダを走査してMarkdownを生成する。`.gitignore` は尊重され、`--exclude-dir` は対象ルートからの相対パスで判定する"
)]
#[command(after_help = BUILD_EXAMPLES)]
pub struct BuildArgs {
    #[command(flatten)]
    pub shared: SharedArgs,

    /// 出力先のMarkdownファイル
    #[arg(short, long)]
    pub output: Option<PathBuf>,
}

#[derive(Debug, Clone, Args)]
#[command(
    about = "対象ファイルと除外ファイルを確認する。`--exclude-dir` は対象ルートからの相対パスで判定する"
)]
#[command(after_help = LIST_EXAMPLES)]
pub struct ListArgs {
    #[command(flatten)]
    pub shared: SharedArgs,
}

impl BuildArgs {
    pub fn target(&self) -> PathBuf {
        self.shared.target.clone()
    }

    pub fn include_hidden(&self) -> bool {
        self.shared.include_hidden
    }

    pub fn exclude_dirs(&self) -> &[PathBuf] {
        &self.shared.exclude_dir
    }

    pub fn verbose(&self) -> bool {
        self.shared.verbose
    }
}

impl ListArgs {
    pub fn target(&self) -> PathBuf {
        self.shared.target.clone()
    }

    pub fn include_hidden(&self) -> bool {
        self.shared.include_hidden
    }

    pub fn exclude_dirs(&self) -> &[PathBuf] {
        &self.shared.exclude_dir
    }

    pub fn verbose(&self) -> bool {
        self.shared.verbose
    }
}

impl BuildArgs {
    pub fn new(
        target: PathBuf,
        include_hidden: bool,
        verbose: bool,
        output: Option<PathBuf>,
    ) -> Self {
        Self {
            shared: SharedArgs {
                target,
                include_hidden,
                exclude_dir: Vec::new(),
                verbose,
            },
            output,
        }
    }

    pub fn target_ref(&self) -> &PathBuf {
        &self.shared.target
    }
}

impl ListArgs {
    pub fn new(target: PathBuf, include_hidden: bool, verbose: bool) -> Self {
        Self {
            shared: SharedArgs {
                target,
                include_hidden,
                exclude_dir: Vec::new(),
                verbose,
            },
        }
    }

    pub fn target_ref(&self) -> &PathBuf {
        &self.shared.target
    }
}
