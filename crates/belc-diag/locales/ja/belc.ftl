## ラベル

label-error = エラー

## 字句エラー

lex-unknown-token = 不明なトークン `{ $text }` です
lex-leading-zero = 整数リテラル `{ $literal }` を `0` で始めることはできません

## 構文エラー

parse-expected-expression = 式が必要ですが、`{ $found }` が見つかりました
parse-expected-expression-eof = 式が必要ですが、入力の終わりに達しました
parse-expected-closing-paren = `)` が必要ですが、`{ $found }` が見つかりました
parse-expected-closing-paren-eof = `)` が必要ですが、入力の終わりに達しました
parse-unexpected-token = 演算子か入力の終わりが必要ですが、`{ $found }` が見つかりました

## 意味エラー

sema-literal-out-of-range = 整数リテラル `{ $literal }` は64ビット符号付き整数の範囲を超えています
sema-overflow = `{ $op }` の結果が64ビット符号付き整数の範囲を超えます
sema-division-by-zero = ゼロによる除算です

## コマンドラインのエラー

cli-invalid-extension = `{ $path }` の拡張子が `.belc` ではありません
cli-read-failed = `{ $path }` を読み込めません: { $reason }
cli-invalid-utf8 = `{ $path }` は正しいUTF-8ではありません
cli-write-failed = `{ $path }` に書き込めません: { $reason }
cli-clang-not-found = Clang（`{ $clang }`）を実行できません: { $reason }
cli-clang-failed = Clangが `{ $path }` のコンパイルに失敗しました

## コマンドライン引数のエラー

cli-unknown-lang = 不明な言語 `{ $lang }` です（`en` または `ja` を指定してください）
cli-arg-unknown = 不明な引数 `{ $arg }` です
cli-arg-unknown-command = 不明なコマンド `{ $command }` です
cli-arg-missing-value = `{ $arg }` には値が必要です
cli-arg-invalid-value = `{ $value }` は `{ $arg }` の値として正しくありません
cli-arg-repeated = `{ $arg }` を複数回指定することはできません
cli-arg-conflict = `{ $arg }` と `{ $other }` を同時に指定することはできません
cli-arg-missing = 必須の引数 `{ $arg }` がありません
cli-arg-missing-command = コマンドがありません
cli-arg-invalid = 引数が正しくありません
cli-arg-hint = 詳しくは `belc --help` を実行してください。

## コマンドラインのヘルプ

cli-about = Belcantokコンパイラ
cli-usage-heading = 使い方:
cli-usage = belc [オプション] <コマンド>
cli-commands-heading = コマンド
cli-arguments-heading = 引数
cli-options-heading = オプション
cli-build-about = ソースファイルをコンパイルする
cli-build-usage = belc build [オプション] <ファイル>
cli-value-file = ファイル
cli-value-kind = 種類
cli-value-level = レベル
cli-value-path = パス
cli-value-lang = 言語
cli-arg-file = コンパイルするソースファイル（`.belc`）
cli-opt-emit = 生成するもの: `exe` は実行ファイル（既定）、`c` はCソースのみ
cli-opt-release = `-O2` で最適化し、`target/release` に出力する
cli-opt-opt-level = 最適化レベル: `0`（既定）、`1`、`2`、`3`、`s`、`z`
cli-opt-clang = `clang` の代わりに使うClangの実行ファイルのパス
cli-opt-lang = メッセージの言語: `en`（既定）または `ja`
cli-opt-help = ヘルプを表示する
