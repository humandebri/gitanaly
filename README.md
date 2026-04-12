# gitanaly

`gitanaly` は、ローカルリポジトリを1つのMarkdownにまとめるRust製CLIです。  
`.gitignore` を尊重しつつ、UTF-8 テキストファイルをファイル単位で収録し、除外された項目は理由つきで一覧化します。

AIに渡す前提なら、まず `list` で対象確認し、そのあと `build` を実行する使い方が安全です。

## インストール

このPC全体で使いたいなら、バイナリとしてインストールするのが簡単です。

```bash
cargo install --path .
```

インストール後は、通常 `~/.cargo/bin` が `PATH` に入っていればどこでも使えます。

```bash
gitanaly --help
gitanaly list .
gitanaly build . -o repo_dump.md
```

確認コマンド:

```bash
which gitanaly
gitanaly --version
```

もし `gitanaly` が見つからない場合は、`~/.cargo/bin` が `PATH` に入っているか確認してください。

## 最短の使い方

```bash
cargo run -- list .
cargo run -- build . -o repo_dump.md
```

## よく使うコマンド

通常の出力:

```bash
cargo run -- build . -o repo_dump.md
```

対象確認だけ先にやる:

```bash
cargo run -- list .
```

hidden を含める:

```bash
cargo run -- build . --include-hidden
```

明示的にフォルダを除外する:

```bash
cargo run -- build . --exclude-dir target --exclude-dir node_modules
```

出力先を変える:

```bash
cargo run -- build . -o /tmp/my_repo_dump.md
```

## 出力仕様

- 先頭に Summary を出す
- そのあと Table of Contents を出す
- 本文は `## relative/path` ごとに fenced code block で並べる
- 末尾に Excluded Files を出し、除外理由を付ける

除外理由の例:

- `excluded_dir`: `--exclude-dir` で明示除外したフォルダ
- `gitignored`: `.gitignore` に一致したファイル
- `hidden`: hidden なので既定では除外されたファイル
- `git`: `.git/` ディレクトリ
- `binary`: バイナリ判定されたファイル
- `invalid_utf8`: UTF-8 として読めないファイル
- `symlink_unsupported`: シンボリックリンク
- `io_error`: 読み取り失敗

## 除外ルール

優先的に次のルールで除外されます。

1. `.git/`
2. `--exclude-dir`
3. hidden ただし `--include-hidden` 指定時は含める
4. `.gitignore`
5. binary / invalid UTF-8 / symlink / I/O失敗

`--exclude-dir` の注意:

- 対象ルートからの相対パス完全一致で判定します
- `/` 区切りで考えてください
- `dist` を指定しても `foo/dist` は除外されません
- `foo/dist` を除外したいなら `--exclude-dir foo/dist` と指定します
- 複数回指定できます

## AI向けメモ

- まず `list` で対象と除外理由を確認してから `build` するのが安全です
- トークン量を減らしたい場合は `--exclude-dir` を積極的に使ってください
- 現在は UTF-8 テキストのみ本文に入り、binary は除外一覧に載ります

## 未実装

現在は以下をまだ実装していません。

- `--max-file-size`
- `--extensions`
- ファイル単位の明示除外
