# Task: L2-03 MLIR — 解析・RE・評価 / セキュリティ / クリーンルームリライト

## 共通情報

- OSS: MLIR (コンパイラ用の多段階中間表現基盤) — https://github.com/llvm/llvm-project/tree/main/mlir
- clone先: llvm-project を sparse checkout する場合は `agents/temp/oss2/clones/llvm-project` を L2-02 と共有可 (clone済みなら git 操作せずそのまま読む。未cloneで必要なら `--filter=blob:none --sparse` + `sparse-checkout set mlir mlir/include`)。**L2-02 と同じcloneを使ってもよい。git操作禁止は共通**。
- catalog記載の用途候補: 将来的な複数バックエンド・高水針IRの検討
- 共通規則: `projects/software/oss2/BRIEF-COMMON.md` を必読。

## ファセット R — 解析・リバースエンジニアリング・評価 → `ANALYSIS.md`

作業範囲:
1. 全体構成: MLIR のレイヤ (IR core: Operation/Region/Block/Value/Type/Attribute, Dialect, Op definition (ODS/TableGen), Patterns & Passes, canonicalizer/dialect conversion, interfaces/traits, verifier)。
2. 中核: Op の多相性 (generic print/parse)、region のネストと dominance、pattern rewrite driver (benefit と legality、fold)、dialect conversion フレームワーク、bufferization 等の代表的パイプライン。
3. 公开API: C++ (mlir-c)、Python bindings (mlir python)、Tosa/Linalg/TensorFlow 等の代表dialect例。
4. 評価 (LunaLabs視点): Lang への適用層 (高水準IRとして将来採用か、TOSA/linalg 二重化のコスト)、採用コスト (C++/TableGen/ODS の学習曲線)、代替 (直接 LLVM IR, 独自 multi-level IR)、MLIR単体とLLVM全体の関係 (MLIR は LLVM の subproject であり単体利用も upstream 非推 Turner側の例はある)。
5. 採用分類 (§5.3)・Layer 推奨・リスク。
6. 一次資料・SHA・確認日。

受け入れ: R 共通受け入れ条件どおり。

## ファセット S — セキュリティテスト → `SECURITY.md`

作業範囲:
1. ライセンス: MLIR 部分も Apache-2.0 w/ LLVM-exception。サブコンポーネント同梱の確認。
2. 既知脆弱性: MLIR 関连の advisories / issues (例: verifier DoS, stack overflow on deeply nested IR, pass pipeline crash。公式ソースのみで事実確認)。
3. 脅威モデル: 攻撃者制御入力 = .mlir テキスト (huge nesting, 巨大 constant, 巨大 dense elements attr)、dialect 登録済み plugin。sparse clone 範囲での危険パターン (unbounded recursion in parser/verifier) 調査。
4. SAST: `mlir/lib/IR`, `mlir/lib/Parser` 相当を対象に grep/semgrep で深い再帰・巨大配列確保・unsafe 棚卸し。clone がない場合は Web コード参照。
5. 重大度付き所見・緩和案。

## ファセット W — クリーンルームリライト → `rewrite/`

成果物: Rust crate「mlirmini」。上流コード参照可・コピー禁止。

スコープ:
1. IR core 的: Operation (opcode名/outputs/inputs/attributes/regions), Region, Block (引数付き), Value (reference 型), Type/Attribute (enum + 素のマップ)。
2. Dialect レジストリ + 玩具 dialect「toycalc」 (加算/乗算/比較定数が op、print/parse テキスト round-trip)。
3. Verifier: region 構造、block arg 数、mlir 风 error 报告 (位置相当を省略可、行番号で可)。
4. Pattern rewrite driver:  victims/benefits 概念を单純化 (`x+0 → x` 程度) の繰り返し適用 + canonicalization 的 fixpoint (n 回反復で収束報告)。
5. tests: 正常系・異常系 (verifier 違反検出)・round-trip (print→parse→print 一致性)・rewrite の収束テスト・深いネストの防御 (深さ上限と挙動記録)。

非目標: TableGen/ODS, traits/interfaces, bufferization, lowering to LLVM, Python binding, 全 op 互換。

受け入れ: WSL `cargo test` パス、README/SPEC/LICENSE/DESIGN-NOTES/src/tests。

## 依存関係

INDEPENDENT (L2-02 の成果物は使わない。clone 共有は可)。
