// src/main.rs
// どこで: CLIのエントリーポイント。
// 何を: 引数を解釈してアプリケーション実行に渡す。
// なぜ: mainを薄く保ち、ロジックのテスト容易性を上げるため。
use clap::Parser;
use gitanaly::{cli::Cli, run};

fn main() {
    let cli = Cli::parse();
    if let Err(error) = run(cli) {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
