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
gitanaly list . --format json
gitanaly build . -o repo_dump.md
```

確認コマンド:

```bash
which gitanaly
gitanaly --version
```

もし `gitanaly` が見つからない場合は、`~/.cargo/bin` が `PATH` に入っているか確認してください。

## よく使うコマンド

通常の出力:

```bash
gitanaly build . -o repo_dump.md
```

対象確認だけ先にやる:

```bash
gitanaly list .
```

hidden を含める。ただし `.env` 系は常に除外:

```bash
gitanaly build . --include-hidden
```

明示的にフォルダを除外する:

```bash
gitanaly build . --exclude-dir target --exclude-dir node_modules
```

拡張子で本文対象を絞る:

```bash
gitanaly build . --extensions rs,toml,md -o repo_dump.md
```

ファイル単位で除外する:

```bash
gitanaly build . --exclude-file frontend/src/debug.rs -o repo_dump.md
gitanaly build . --exclude-file-from .gitanaly-exclude -o repo_dump.md
```

出力先を変える:

```bash
gitanaly build . -o /tmp/my_repo_dump.md
```

## 開発時の使い方

```bash
cargo run -- list .
cargo run -- build . -o repo_dump.md
```

## 出力仕様

- 先頭に Summary を出す
- Summary には `Estimated Tokens` を出す
- そのあと Repository Structure を fenced code block 内の tree 形式で出す（ディレクトリには推定トークン数を表示）
- 本文は `### relative/path` ごとの fenced code block で並べ、内部は行番号つきテキストにする
- 末尾改行だけで存在しない EOF 行は追加しない
- 末尾に Excluded Files を出し、除外理由を付ける

除外理由の例:

- `excluded_dir`: `--exclude-dir` で明示除外したフォルダ
- `excluded_file`: `--exclude-file` または `--exclude-file-from` で明示除外したファイル
- `extension_filtered`: `--extensions` 指定に一致しなかったファイル
- `env_file`: `.env` または `.env.*` のため常時除外されたファイル
- `generated_output`: `build` 実行時の出力Markdown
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
3. `.env` / `.env.*`
4. `build` の出力先ファイル
5. hidden ただし `--include-hidden` 指定時は含める
6. `.gitignore`
7. binary / invalid UTF-8 / symlink / I/O失敗

`--exclude-dir` の注意:

- 対象ルートからの相対パス完全一致で判定します
- `/` 区切りで考えてください
- `dist` を指定しても `foo/dist` は除外されません
- `foo/dist` を除外したいなら `--exclude-dir foo/dist` と指定します
- 複数回指定できます
- `..` を含むパスや絶対パスは受け付けません

`--exclude-file` / `--exclude-file-from` の注意:

- 対象ルートからの相対ファイルパス完全一致で判定します
- `frontend/src/debug.rs` のように `/` 区切りで指定します
- `..` を含むパス、絶対パス、末尾 `/` は受け付けません
- `--exclude-file-from` は 1行1パスです
- 空行と `#` で始まる行は無視されます

`--extensions` の注意:

- `--extensions rs,md,toml` のようにカンマ区切りで指定します
- ドット付き指定も受け付けますが、基本はドットなしを想定します
- 指定した拡張子だけを本文対象に残します
- 拡張子なしファイルは `--extensions` 指定時に除外されます
- `--exclude-dir` は場所で絞り、`--extensions` は種類で絞ります

`.env` の注意:

- `.env` と `.env.*` は常に除外されます
- `--include-hidden` を付けても含まれません

`build` の出力先について:

- 出力先が対象ルート配下にある場合、そのMarkdownファイル自身は今回の収録対象から自動で除外されます
- `list` は現時点で存在するファイルをそのまま表示するため、生成済みの出力Markdownも一覧に出ます

## AI向けメモ

- まず `list` で対象と除外理由を確認してから `build` するのが安全です
- 機械処理やAI連携には `gitanaly list . --format json` が使えます
- トークン量を減らしたい場合は `--exclude-dir` を積極的に使ってください
- `Estimated Tokens` は本文だけでなく、Summary・tree・見出し・除外一覧を含むダンプ全体の概算です
- 現在は UTF-8 テキストのみ本文に入り、binary は除外一覧に載ります
- `.env` 系は安全のため常に除外されます
- Markdown本文に ````` を含むファイルでも、出力の fenced code block が壊れないようにしています

## 未実装

現在は以下をまだ実装していません。

- `--max-file-size`
