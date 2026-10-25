# Task: L2-06 Oxc — 解析・RE・評価 / セキュリティ / クリーンルームリライト

## 共通情報

- OSS: Oxc (JavaScript/TypeScript向け高性能ツール群) — https://github.com/oxc-project/oxc
- clone先: `agents/temp/oss2/clones/oxc` (未clone。`--depth 1 --filter=blob:none --sparse` + `sparse-checkout set crates README.md` 推奨)
- catalog記載の用途候補: パーサ、リンター、変換処理などの比較
- 共通規則: `projects/software/oss2/BRIEF-COMMON.md` を必読。

## ファセット R — 解析・リバースエンジニアリング・評価 → `ANALYSIS.md`

作業範囲:
1. 全体構成: napi/node packages, crates (oxc_allocator, oxc_ast, oxc_parser, oxc_semantic, oxc_transformer, oxc_codegen, oxc_linter, oxc_resolver, oxc_span, oxc_diagnostics)、oxlint CLI。
2. 中核: allocator 思想 (bump arena, `Box` 代替、Copy-on-write なし)、parser の手書き+generated 部分、semantic (symbol/scope/reference)、linter の rule アーキテクチャ、codegen の sourcemap、並列化 (rayon) の使われ方。
3. 公开API: crate 分割と各 crate の public API、oxlint の plugin/rule 追加方法、node bindings。
4. 評価 (LunaLabs視点): JS/TS周辺ツール (lint/transform/parser) での利用層、arena allocator 設計の言語ランタイムへの示唆、ビルド・API安定性、ライセンス (MIT)、SWC との比較 (事実ベース、L2-05 の成果物が出ていれば参照可だが待たない)。
5. 採用分類 (§5.3)・Layer 推奨・リスク。
6. 一次資料・SHA・確認日。

## ファセット S — セキュリティテスト → `SECURITY.md`

作業範囲:
1. ライセンス: crates/ の LICENSE (MIT)・napi 依存・同梱物。
2. 既知脆弱性: oxc/oxlint の advisories・issues (parser crash, stack overflow, unsafe arena の規約違反、CI の supply chain 事件があれば) を公式ソースで確認。
3. 脅威モデル: 攻撃者制御入力 = JS/TS ソース、linter config、npm tarball 経由のバイナリ配布、arena allocator の unsafe 契約 (use-after-free 相当の混入リスク)。
4. SAST: sparse 範囲 (`crates/oxc_allocator`, `crates/oxc_parser`, `crates/oxc_ast`) に対して grep/semgrep + 手動で unsafe ブロックの契約・再帰・巨大alloc 棚卸し。clone なければ Web 参照。
5. 重大度付き所見・緩和案。

## ファセット W — クリーンルームリライト → `rewrite/`

成果物: Rust crate「oxcmini」。上流参照可・コピー禁止。

スコープ (小型 arena + parser + lint):
1. Bump arena allocator: `bumpalo` 的 API を自前実装 (alloc/dealloc noop の bump bump、align 処理、巨大alloc時の chunk 分割、drop 时まとめ释放)。unsafe は最小限・各 unsafe に安全根拠コメント。
2. JS parser サブセット (式・文・let/const・関数・arrow・if/for・return・クラス宣言見出し程度) → arena 上の AST。line/col span 付き。
3. Semantic 最小: scope/変数参照の宣言解決 (未宣言変数検出のため)。
4. Linter: 3 rules (no-debugger, no-unused-vars-lite, eqeqeq) + rule trait + 診断出力 (位置・rule名)。
5. tests: allocator (align/n chunk/巨大alloc)、parser (正常・異常・境界)、semantic (未宣言検出)、lint (違反検出の各rule)。並列 (rayon 不要)。

非目標: module system, JSX/TS, transformer/codegen (L2-05 側の役割), oxlint 互換 rule set, napi。

受け入れ: WSL `cargo test` パス、README/SPEC/LICENSE/DESIGN-NOTES/src/tests。

## 依存関係

INDEPENDENT。
