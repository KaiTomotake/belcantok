## ラベル

label-error = エラー

## 字句エラー

lex-unknown-token = 不明なトークン `{ $text }` です
lex-leading-zero = 整数リテラル `{ $literal }` を `0` で始めることはできません
lex-invalid-suffix = 整数リテラルの接尾辞 `{ $suffix }` は不明です（`i8`、`i16`、`i32`、`i64`、`u8`、`u16`、`u32`、`u64` のいずれかを指定してください）

## 構文エラー

parse-expected-item = `fn` か `type` が必要ですが、`{ $found }` が見つかりました
parse-expected-token = `{ $expected }` が必要ですが、`{ $found }` が見つかりました
parse-expected-token-eof = `{ $expected }` が必要ですが、入力の終わりに達しました
parse-expected-name = 名前が必要ですが、`{ $found }` が見つかりました
parse-expected-name-eof = 名前が必要ですが、入力の終わりに達しました
parse-expected-type = 型が必要ですが、`{ $found }` が見つかりました
parse-expected-type-eof = 型が必要ですが、入力の終わりに達しました
parse-expected-expression = 式が必要ですが、`{ $found }` が見つかりました
parse-expected-expression-eof = 式が必要ですが、入力の終わりに達しました
parse-chained-comparison = 比較演算子を続けて書くことはできません
parse-else-if = `else if` は書けません。`elif` を使ってください
parse-invalid-assignment-target = `{ $op }` の左辺は変数でなければなりません

## 意味エラー

sema-literal-out-of-range = 整数リテラル `{ $literal }` は `{ $type }` の範囲を超えています
sema-overflow = `{ $op }` の結果が `{ $type }` の範囲を超えます
sema-division-by-zero = ゼロによる除算です
sema-conversion-out-of-range = 値 `{ $value }` は `{ $type }` の範囲を超えています
sema-negative-unsigned = 符号なしの型 `{ $type }` に `-` を適用することはできません
sema-invalid-operand = `{ $op }` を型 `{ $type }` の値に適用することはできません
sema-operand-mismatch = `{ $op }` の両辺の型が異なります: `{ $lhs }` と `{ $rhs }`
sema-type-mismatch = 型 `{ $expected }` の値が必要ですが、`{ $found }` が見つかりました
sema-void-value = この関数呼び出しは値を返しません
sema-undefined-variable = 変数 `{ $name }` は定義されていません
sema-undefined-function = 関数 `{ $name }` は定義されていません
sema-undefined-type = 型 `{ $name }` は定義されていません
sema-function-as-value = `{ $name }` は関数であり、変数ではありません
sema-not-a-function = `{ $name }` は変数であり、関数ではありません
sema-wrong-argument-count = `{ $name }` の引数の個数が正しくありません: { $expected } 個が必要ですが、{ $found } 個が渡されました
sema-condition-not-bool = 条件の型は `bool` でなければなりませんが、`{ $found }` が見つかりました
sema-range-not-integer = 範囲の両端は整数でなければなりませんが、`{ $found }` が見つかりました
sema-range-mismatch = 範囲の両端の型が異なります: `{ $start }` と `{ $end }`
sema-outside-loop = `{ $keyword }` はループの中でのみ使えます
sema-return-value-unexpected = この関数は値を返しません
sema-return-value-missing = `return` には型 `{ $type }` の値が必要です
sema-missing-return = 関数 `{ $name }` は、すべての経路で型 `{ $type }` の値を返さなければなりません
sema-duplicate-function = 関数 `{ $name }` が複数回定義されています
sema-duplicate-type = 型 `{ $name }` が複数回定義されています
sema-duplicate-parameter = 引数 `{ $name }` が複数回定義されています
sema-type-cycle = 型 `{ $name }` の定義が自分自身を参照しています
sema-missing-main = プログラムに `main` 関数がありません
sema-main-parameters = `main` は引数をとれません
sema-main-return-type = `main` が返せるのは `int` だけですが、`{ $found }` が見つかりました

## コンパイルされたプログラムが報告するエラー

runtime-overflow = 整数のオーバーフローです
runtime-division-by-zero = ゼロによる除算です
runtime-conversion = 値が変換先の型の範囲を超えています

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
cli-opt-release = `-O2` で最適化し、`build/release` に出力する
cli-opt-opt-level = 最適化レベル: `0`（既定）、`1`、`2`、`3`、`s`、`z`
cli-opt-clang = `clang` の代わりに使うClangの実行ファイルのパス
cli-opt-runtime-lang = コンパイルしたプログラムが実行時に報告するエラーの言語: `en`（既定）または `ja`
cli-opt-lang = コンパイラのメッセージの言語: `en`（既定）または `ja`
cli-opt-help = ヘルプを表示する
