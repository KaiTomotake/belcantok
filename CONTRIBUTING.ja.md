# Belcantok への貢献

[English](./CONTRIBUTING.md) | [日本語](./CONTRIBUTING.ja.md)

## ライセンス

あなたが別段の意思を明示しない限り、Apache-2.0 ライセンスの定義に従ってあなたが本作品に含める目的で意図的に提出した貢献は、追加の条項や条件なしに、MIT OR Apache-2.0 のデュアルライセンスで提供されるものとします。

## 開発の手順

### ブランチと PR

- 開発は `main` ブランチで行っています。
- `main` への直接のプッシュは認められていません。必ずブランチを作成し、PR を送ってください。
- PR がマージされるには、すべてのステータスチェックに通過し、1 名以上の承認を得る必要があります。

### ローカルでのチェック

PR を送る前に、ローカルで以下のコマンドを実行してください。

```bash
cargo test --locked --workspace -- --nocapture
cargo clippy --tests --workspace --locked
cargo +nightly fmt
yamlfmt -lint ./.github/workflows/*.yaml  # Actions のファイルを変更した場合のみ
```

### 依存関係の追加

依存関係を追加する場合は、以下のコマンドも実行してください。

```bash
cargo audit
```

なお、コピーレフトのライセンスを持つ依存関係は追加できません。

### コミットメッセージと PR のタイトル

コミットメッセージと PR のタイトルは [`@commitlint/config-conventional`](https://github.com/conventional-changelog/commitlint/tree/master/%40commitlint/config-conventional) に準拠してください。使用できる type は以下のとおりです。

| type       | 説明                                                                 |
| ---------- | -------------------------------------------------------------------- |
| `feat`     | 新しい機能を追加する変更                                             |
| `fix`      | バグを修正する変更                                                   |
| `docs`     | ドキュメントのみの変更                                               |
| `style`    | コードの意味に影響しない変更（空白、フォーマット、セミコロンの付け忘れなど） |
| `refactor` | バグ修正でも機能追加でもないコードの変更                             |
| `perf`     | パフォーマンスを改善するコードの変更                                 |
| `test`     | 不足しているテストの追加や、既存テストの修正                         |
| `build`    | ビルドシステムや外部依存関係に関する変更                             |
| `ci`       | CI の設定ファイルやスクリプトの変更                                  |
| `chore`    | src やテストのファイルを変更しない、その他の変更                     |
| `revert`   | 以前のコミットを取り消す変更                                         |
