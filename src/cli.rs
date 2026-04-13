// src/cli.rs
// どこで: コマンドライン引数の定義。
// 何を: build/list サブコマンドと共通オプションを表現する。
// なぜ: 引数の仕様を1か所で明確に管理するため。
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

const TOP_LEVEL_EXAMPLES: &str = "Examples:\n  gitanaly list .\n  gitanaly list . --format json\n  gitanaly build . -o repo_dump.md\n  gitanaly build . --exclude-dir target --exclude-dir node_modules\n  gitanaly build . --exclude-file frontend/src/debug.rs -o repo_dump.md\n  gitanaly build . --extensions rs,md,toml -o repo_dump.md";
const BUILD_EXAMPLES: &str = "Examples:\n  gitanaly build .\n  gitanaly build . -o repo_dump.md\n  gitanaly build . --include-hidden --exclude-dir target --exclude-dir node_modules\n  gitanaly build . --exclude-file frontend/src/debug.rs -o repo_dump.md\n  gitanaly build . --exclude-file-from .gitanaly-exclude -o repo_dump.md\n  gitanaly build . --extensions rs,md,toml -o repo_dump.md\n\nNotes:\n  .env と .env.* は常に除外されます\n  --extensions はドットなしの拡張子をカンマ区切りで指定します\n  --exclude-file は対象ルートからの相対パス完全一致で判定します";
const LIST_EXAMPLES: &str = "Examples:\n  gitanaly list .\n  gitanaly list . --verbose\n  gitanaly list . --format json\n  gitanaly list . --exclude-dir dist\n  gitanaly list . --exclude-file frontend/src/debug.rs\n  gitanaly list . --extensions rs,md\n\nNotes:\n  .env と .env.* は常に除外されます\n  --extensions 指定時は拡張子なしファイルを除外します";

#[derive(Debug, Parser)]
#[command(name = "gitanaly")]
#[command(version)]
#[command(propagate_version = true)]
#[command(
    about = "`.gitignore` を尊重しながらローカルリポジトリを1つのMarkdownにまとめるCLI。`.env` 系は常に除外する"
)]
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

    /// 対象ルートからの相対パス完全一致で除外するファイル。複数回指定可能
    #[arg(long, value_name = "RELATIVE_PATH")]
    pub exclude_file: Vec<PathBuf>,

    /// 1行1パスのファイル一覧から除外対象を読み込む。複数回指定可能
    #[arg(long, value_name = "FILE")]
    pub exclude_file_from: Vec<PathBuf>,

    /// 収録対象に残す拡張子をカンマ区切りで指定する。例: rs,md,toml
    #[arg(long, value_name = "EXTENSIONS")]
    pub extensions: Option<String>,

    /// 詳細ログを表示する
    #[arg(long)]
    pub verbose: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ListFormat {
    Text,
    Json,
}

#[derive(Debug, Clone, Args)]
#[command(
    about = "指定フォルダを走査してMarkdownを生成する。`.gitignore` は尊重され、`.env` 系は常に除外され、`--exclude-dir` は対象ルートからの相対パスで判定する"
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
    about = "対象ファイルと除外ファイルを確認する。`.env` 系は常に除外され、`--exclude-dir` は対象ルートからの相対パスで判定する"
)]
#[command(after_help = LIST_EXAMPLES)]
pub struct ListArgs {
    #[command(flatten)]
    pub shared: SharedArgs,

    /// 出力形式。text はツリー表示、json は機械可読形式
    #[arg(long, value_enum, default_value_t = ListFormat::Text)]
    pub format: ListFormat,
}

impl BuildArgs {
    pub fn include_hidden(&self) -> bool {
        self.shared.include_hidden
    }

    pub fn exclude_dirs(&self) -> &[PathBuf] {
        &self.shared.exclude_dir
    }

    pub fn exclude_files(&self) -> &[PathBuf] {
        &self.shared.exclude_file
    }

    pub fn exclude_file_from(&self) -> &[PathBuf] {
        &self.shared.exclude_file_from
    }

    pub fn extensions(&self) -> Option<&str> {
        self.shared.extensions.as_deref()
    }

    pub fn verbose(&self) -> bool {
        self.shared.verbose
    }
}

impl ListArgs {
    pub fn include_hidden(&self) -> bool {
        self.shared.include_hidden
    }

    pub fn exclude_dirs(&self) -> &[PathBuf] {
        &self.shared.exclude_dir
    }

    pub fn exclude_files(&self) -> &[PathBuf] {
        &self.shared.exclude_file
    }

    pub fn exclude_file_from(&self) -> &[PathBuf] {
        &self.shared.exclude_file_from
    }

    pub fn extensions(&self) -> Option<&str> {
        self.shared.extensions.as_deref()
    }

    pub fn verbose(&self) -> bool {
        self.shared.verbose
    }

    pub fn format(&self) -> ListFormat {
        self.format
    }
}

impl BuildArgs {
    pub fn target_ref(&self) -> &PathBuf {
        &self.shared.target
    }
}

impl ListArgs {
    pub fn target_ref(&self) -> &PathBuf {
        &self.shared.target
    }
}
