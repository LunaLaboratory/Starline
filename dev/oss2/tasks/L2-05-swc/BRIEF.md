# Task: L2-05 SWC — 解析・RE・評価 / セキュリティ / クリーンルームリライト

## 共通情報

- OSS: SWC (JavaScript/TypeScript向けコンパイラ・ツール群) — https://github.com/swc-project/swc
- clone先: `agents/temp/oss2/clones/swc` (未clone。`--depth 1 --filter=blob:none --sparse` + `sparse-checkout set crates packages README.md` 推奨。swc は monorepo で多数 crate)
- catalog記載の用途候補: LunaLabsのJS/TSランタイム周辺ツールを評価
- 背景: 本repoの `projects/software/bang-runtime/` (natsune 担当, JS/TSランタイム) が存在。他agent領域は触らない。
- 共通規則: `projects/software/oss2/BRIEF-COMMON.md` を必読。

## ファセット R — 解析・リバースエンジニアリング・評価 → `ANALYSIS.md`

作業範囲:
1. 全体構成: monorepo (crates/swc, swc_ecma_parser, swc_ecma_ast, swc_ecma_visit, swc_ecma_codegen, swc_ecma_transforms_*, swc_common の sourcemap/spans、node binding via napi)。
2. 中核: 字句/構文解析 (tsx/jsx 対応)、AST 構造 (span 重視、Rust enum)、visit/pass フレームワーク (Fold トレイト chain)、codegen と sourcemap 生成、diagnostics 体系 (es-printer 相当)。
3. 公开API: Node binding (transformSync), plugin system (experimental), wasm target 有無。
4. 評価 (LunaLabs視点): JS/TSランタイム周辺 (型除去、トランスパイル、lint 的検査) での利用層、parser AST の再利用性 (bang-runtime 独自 AST との対応)、ビルド重さ、API安定性 (semver/破壊的変更の历史)、ライセンス (Apache-2.0)、代替 (oxc, babel 等との比較表 — 事実ベース)。
5. 採用分類 (§5.3)・Layer 推奨・リスク。
6. 一次資料・SHA・確認日。

## ファセット S — セキュリティテスト → `SECURITY.md`

作業範囲:
1. ライセンス: crates/ の LICENSE、napi 依存、サードパーティの同梱。
2. 既知脆弱性: swc に限定 (swc_ecma_parser の stack overflow / 深いネスト、旧 `swc` crate の RUSTSEC、node binding のデータ変換) を公式ソースで確認。
3. 脅威モデル: 攻撃者制御入力 = .ts/.tsx/.js ソース (パーサが非信頼入力)、plugin (WASM)、Node FFI 境界。無限ループ/再帰 DoS、sourcemap のパス漏洩。
4. SAST: sparse 範囲 (`crates/swc_ecma_parser`, `crates/swc_ecma_ast`, `crates/swc_common`) に対して clippy ではなく grep/semgrep + 手動で unsafe/再帰/巨大alloc 棚卸し。clone なければ Web 参照。
5. 重大度付き所見・緩和案。

## ファセット W — クリーンルームリライト → `rewrite/`

成果物: Rust crate「swcmini」。上流参照可・コピー禁止。

スコープ (小型 TS→JS type-erase パイプライン):
1. パーサ: TS サブセット (function/let/const/interface/type alias/enum/import/export + JS 基本式・文・arrow) の hand-written parser (AST + input spans、line/col 計算)。
2. Transform: type erasure (interface/type alias/as/非null assertion/enum → JS enum or IIFE)、decorator は非目标。
3. Codegen: 素朴な JS 出力 (インデント保持、semicolon policy を SPEC で明記)。
4. tests: 正常系 (各TS機能の出力確認)、異常系 (構文エラーの position と kind)、境界 (空ファイル・深いネストの式)、round-trip (parse→codegen→parse 一致性)。
5. Diagnostics: 位置情報付き error type (N種)。

非目標: sourcemap、module resolution、JSX、完全ES2022、node binding、plugin、ESLint 的検査。

受け入れ: WSL `cargo test` パス、README/SPEC/LICENSE/DESIGN-NOTES/src/tests。

## 依存関係

INDEPENDENT (`projects/software/bang-runtime/` には触らない)。
