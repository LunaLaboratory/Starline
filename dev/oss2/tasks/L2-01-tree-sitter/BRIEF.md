# Task: L2-01 tree-sitter — 解析・RE・評価 / セキュリティ / クリーンルームリライト

## 共通情報

- OSS: tree-sitter (増分構文解析・構文木生成)
- URL: https://github.com/tree-sitter/tree-sitter
- clone先: `agents/temp/oss2/clones/tree-sitter` (**既にclone済み。HEAD: e9930e0915685efb98a9d325b8f23dfdb9e99559**。再clone不要・git操作禁止)
- catalog記載の用途候補: Lang の構文ハイライト、エディター連携、構文解析ツール
- 重要 (catalog注意): Lang 独自言語仕様の代替として扱わない。どの層を使うかを分けて評価する。
- 共通規則: `projects/software/oss2/BRIEF-COMMON.md` を必読。

## ファセット R — 解析・リバースエンジニアリング・評価 → `ANALYSIS.md`

作業範囲:
1. 全体構成: `lib/` (C runtime) と `crates/` (Rust bindings, 例: parser/language/binding) の責務分担、CRuby/Py/Go等のbinding構造。
2. 中核アルゴリズム: LR parse tables の module化 (grammar.json → table)、incremental parsing (edit適用時のtree reuse、`ts_tree_edit` と re-parse の範囲特定)、error recovery (ERROR node)、node walk/query API、language injection。
3. 公开API面: C ABI (`ts_parser_parse` 等)、Rust API (`Parser`/`Tree`/`Node`/`Query`)、streaming/iterator。
4. 評価 (LunaLabs視点): Lang への適用層 (syntax tree/query のみ統合 vs 独自パーサ置換)、導入コスト (C依存・ビルド・grammar生成)、API安定性、grammar資産 (公式grammarsの再利用可能性と各ライセンス)、代替 (独自LALR, comby)。
5. 採用分類 (§5.3) と Layer 推奨。リスク (grammar の供給網、C実装のメモリ安全)。
6. 一次資料: README/docs の該当URL、コミットSHA、確認日。

受け入れ: モジュール図 (テキスト)、データフロー (parse/edit/reparse)、API表、評価テーブル、分類、リスク、参考資料。事実/推測/提案を分離。

## ファセット S — セキュリティテスト → `SECURITY.md`

作業範囲:
1. ライセンス検証: LICENSE 原文・SPDX・`lib/` と各 crate・公式 grammar のライセンス表記。
2. 既知脆弱性: GitHub Security Advisories・CVE・issue tracker から tree-sitter 本体とランタイムの既知問題 (特に `lib/` の C コード、parser stack、`ts_node_*` API の misuse) を調査。公式ソースのみ。
3. 脅威モデル: 攻撃者制御入力 = grammar files (ネイティブコードをコンパイル・実行する!), 巨大/深いネスト入力、edit操作。editor 経由の grammar 読み込みサプライチェーン。
4. SAST: clone済みコードに対して実施可能な範囲で (clippy on crates/、semgrep or grep ベースの手動検査: memcpy/strlen/sprintf 使用箇所、unsafe ブロック、配列アクセス)。実行結果を記録。
5. 所見を重大度 (critical/high/medium/low/info) 付きで列挙、緩和案を提示。未確認は「懸念」として分離。

受け入れ: 上記5点。ローカル解析のみ。外部への負荷・スキャン禁止。

## ファセット W — クリーンルームリライト → `rewrite/`

成果物: Rust crate「tsmini」。上流コードは**読んでよいがコピーしてはいけない**。設計はドキュメントと独立観察から。

スコープ (これ以上広げない):
1. 文法定義 (独自JSON or DSL) → SLR/LALR テーブル生成 (衝突時は明示的エラー)。
2. トイ文法 (JSON サブセット相当) のパース → CST (位置情報・親子・子ノード走査)。
3. 冪等な edit API: 単一文字単位の挿入/削除 → 影響ノード特定 → 部分再パース → 無変更部分はtree再利用。
4. 入力: `"(1,[2,3])"` 系。ERROR node 相当の簡易error recovery (壊れたトークンを1トークンスキップ)。
5. tests: 正常系・異常系・境界 (深いネスト・巨大入力・edit連打)・ラウンドトリップ (tree→source spans)。

非目標: 全言語対応、query language、完全なLALR最適化、外部grammar互換、Cバインディング、並列パース。

受け入れ: WSL `cargo test` パス (または理由明記)、README (目的/使い方/制限/ビルド)、SPEC.md (テーブル生成・edit reuse の設計)、LICENSE (独自実装の明記)、DESIGN-NOTES.md (参考にした公開情報一覧)、src/ と tests/。

## 依存関係

INDEPENDENT (R/S/W 相互に待たなくてよい)。読むのは BRIEF のみ。
