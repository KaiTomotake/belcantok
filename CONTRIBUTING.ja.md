# Belcantokへの貢献

[English](CONTRIBUTING.md)

## バグの報告と機能の要望

[Issue](https://github.com/KaiTomotake/belcantok/issues) を作成してください。バグの場合は、それを再現するソースファイル、実行したコマンド、期待した結果を書いてください。

セキュリティ上の脆弱性は、別の方法で報告します。[SECURITY.ja.md](SECURITY.ja.md)を参照してください。

## 変更の提案

メンテナーによるものも含め、すべての変更は `main` ブランチへのプルリクエストを通し、マージの前にレビューを受けます。

1. リポジトリをフォークし、変更用のブランチを作成します。
2. 変更を行い、そのテストを追加します（[テスト](#テスト) を参照）。
3. [チェック](#チェック) に挙げたコマンドを実行します。
4. 変更の内容と理由を書いたプルリクエストを作成します。

コミットメッセージは[Conventional Commits](https://www.conventionalcommits.org/ja/v1.0.0/) に従います。例：`feat(parser): add support for if expressions`。プルリクエストごとに、ワークフローがこれを検査します。

## テスト

リポジトリのルートで、テストスイート全体を実行します。

```
cargo test --workspace
```

`crates/belc/tests` のテストはBelcantokのプログラムをコンパイルして実行するため、`PATH` 上に `clang` が必要です。

主要な新機能を追加する変更は、同じプルリクエストで、その機能のテストを自動テストスイートに追加しなければなりません。バグを修正する変更は、修正がなければ失敗するテストを追加してください。

## チェック

次のコマンドがプルリクエストで実行され、すべて成功する必要があります。それぞれのコマンドは、プルリクエストが対応する欄のファイルのいずれかを変更する場合にのみ実行されます。

| コマンド | 実行される条件（プルリクエストが変更するファイル） |
|---|---|
| `cargo test --locked --workspace` | `crates/**`、`Cargo.toml`、`Cargo.lock`、`rust-toolchain.toml`、`.github/workflows/**` |
| `cargo clippy --all-targets --workspace --locked -- --deny warnings` | `crates/**`、`Cargo.toml`、`Cargo.lock`、`rust-toolchain.toml`、`.github/workflows/**` |
| `cargo +nightly-2026-11-17 fmt --check` | `crates/**`、`Cargo.toml`、`rustfmt.toml`、`.github/workflows/**` |

整形に上記のnightlyツールチェーンを使うのは、`rustfmt.toml` がstableでは使えないオプションを使っているためです。
