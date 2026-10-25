# REPO-REGISTER

`projects/software/oss/` 配下の成果物台帳。1プロジェクト1行。

| プロジェクト | 目的 | 状態 (STATUS.md) | ライセンス | 担当 | 検証 (build/test/CI) | 保守 |
|---|---|---|---|---|---|---|
| repo-template | 共通テンプレート (CI・Issue/PR・SECURITY) | research | 未定 | 未割当 | 未実施 | 未定 |
| slog | 構造化ログ | research | 未定 | 未割当 | 未実施 | 未定 |
| integrity | チェックサム・整合性検証 | research | 未定 | 未割当 | 未実施 | 未定 |
| license-ledger | OSS ライセンス台帳・スキャナー | research | 未定 | 未割当 | 未実施 | 未定 |
| lang-bench | Lexer/Parser ベンチマーク | research | 未定 | 未割当 | 未実施 | 未定 |
| procwrap | 子プロセス実行ラッパー | research | 未定 | 未割当 | 未実施 | 未定 |

STATUS の値: `research` / `prototype` / `experimental` / `candidate` / `stable` / `archived`
(試作を安易に `stable` と宣言しない — 親方針 §6)

## 規約

- 構成は親方針 §6 に従う: README・LICENSE・NOTICE(必要時)・CONTRIBUTING・SECURITY・
  CHANGELOG・STATUS・SPEC(該当時)・src・tests・benchmarks(性能主張時)・docs・examples・
  .github/workflows
- この repo は Obsidian 保管庫 Alice と一体なので、nested git repo は作らない
- 依存バージョンは固定しロックファイルを commit する
