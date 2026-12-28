# Belcantok

[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/18911/badge)](https://www.bestpractices.dev/projects/18911)

[English](README.md)

Belcantokは、静的に型付けされた小さなプログラミング言語です。コンパイラの`belc` は、BelcantokのソースファイルをC23に変換し、Clangを使ってそのCから実行ファイルを作ります。

この言語は、小さな核から少しずつ開発しています。バージョン0.2.0には、関数、変数、幅の決まった整数型、`bool`、型エイリアス、`if`、`while`、`for` があります。デバッグビルドでは、整数のオーバーフロー、ゼロによる除算、範囲外の型変換が起きると、見過ごされることなく、ソース上の位置を表示してプログラムが停止します。

```
fn gcd(a: int, b: int) -> int {
    while b != 0 {
        let rest = a % b;
        a = b;
        b = rest;
    }
    return a;
}

fn main() {
    print gcd(48, 18);
}
```

## コンパイラの入手

ビルド済みのバイナリはまだありません。ソースからコンパイラをビルドしてください。

次のものが必要です。

- [Rust](https://www.rust-lang.org/ja/tools/install)。`rust-toolchain.toml` に書かれたバージョンは、`rustup` が自動でインストールします。
- C23に対応した [Clang](https://clang.llvm.org/)。`PATH` 上で `clang` として実行できる必要があります。開発ではClang 18を使っています。

```
git clone https://github.com/KaiTomotake/belcantok.git
cd belcantok
cargo build --release
```

コンパイラは `target/release/belc`（Windowsでは `belc.exe`）に作られます。隣の`locales` ディレクトリにはメッセージの翻訳が入っているため、実行ファイルを移動するときは一緒に移動してください。

## 使い方

上のプログラムを `main.belc` として保存し、コンパイルして実行します。

```
belc build main.belc
./build/debug/main
```

`6` と表示されます。生成されたCのソースは、実行ファイルの隣に`build/debug/main.c` として残ります。

メッセージを日本語にするには、`--lang ja` を付けます。

## ドキュメント

- [コマンドラインリファレンス](docs/cli.ja.md)：`belc` のコマンド、オプション、環境変数、出力ファイル、終了コード。
- [言語リファレンス](docs/language.ja.md)：言語の構文と挙動。
- [変更履歴](CHANGELOG.md)（英語）：各バージョンの変更点。

## フィードバックと貢献

- バグの報告と機能の要望は、[Issue](https://github.com/KaiTomotake/belcantok/issues) に投稿してください。
- 変更を提案する方法は、[CONTRIBUTING.ja.md](CONTRIBUTING.ja.md) を参照してください。
- セキュリティ上の脆弱性を報告する方法は、[SECURITY.ja.md](SECURITY.ja.md) を参照してください。脆弱性を公開のIssueで報告しないでください。

## ライセンス

Belcantokは、[MITライセンス](LICENSES/LICENSE-MIT) と[Apacheライセンス バージョン2.0](LICENSES/LICENSE-APACHE) のどちらかを選んで利用できます。
