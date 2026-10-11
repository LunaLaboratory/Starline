# L2-03 S MLIR セキュリティ監査

- 実施日: 2026-10-11 (utc+9)
- 対象: mlir (llvm-project subproject)、https://github.com/llvm/llvm-project/tree/main/mlir
- 方法: (1) LLVM SECURITY.md の適用確認 (MLIR も subproject として同 scope) (2) MLIR 関連 CVE・issue の公開調査 (3) mlir-c の攻撃面の脅威モデル。**ローカル mlir ソースは sparse 対象外のためローカル SAST は未実施** (方法の限界を明記)。外部スキャン・負荷なし。

## 1. ライセンス検証 (事実)

- MLIR 部分も **Apache-2.0 w/ LLVM Exceptions** (llvm/LICENSE.TXT、L2-02 で確認)。
- 同梱: mlir/utils/vscode の node 依存に CVE-2022-25883/3517 の履歴 → GHSA-g72r-487m-m6hh。**修正済 (PR 144479)**。採用時に version pin を確認。

## 2. 既知脆弱性 (調査結果・事実)

| ID | 内容 | 状態 |
|---|---|---|
| CVE-2023-29932 | segfault: `mlir::IROperand` (commit fdbc55a5) | Patched (tracker) |
| CVE-2023-29933 | segfault: `mlir::Block::getArgument` | Patched |
| CVE-2023-29934 | segfault: `mlir::Type::getDialect()` | Patched |
| CVE-2023-29939 | segfault: `mlir::spirv::TargetEnv` (TargetEnvAttr) | Patched |
| CVE-2023-29941 | segfault: `matchAndRewriteSortOp` (sparse_tensor) | Patched |
| CVE-2023-29942 | segfault: `mlir::Type::isa` | Patched |
| CVE-2023-29935 | assertion failure (replacements.count(op)) | Patched |
| llvm#132856 | Parser crashes on unregistered operation with dialect name (crash-on-valid) | open issue |
| llvm#159732 | TOSA TableOp verifier assertion on unranked tensor | open issue |

**LLVM 公式 position**: tools は malicious input に hardening しない (L2-02-S 参照)。MLIR の `.mlir` パーサ/verifier の crash は Issue 扱い。

## 3. 脅威モデル (推測・設計根拠あり)

| 攻撃者制御入力 | 経路 | リスク |
|---|---|---|
| **`.mlir` テキスト** | mlir-opt / mlir-c parse / dialect conversion | 深いネストの再帰、未登録dialect名でのクラッシュ (#132856)、巨大定数・dense attr のメモリ増大 |
| **bytecode 形式** | BytecodeReader | versioning/upgrade 経路の解析バグ |
| verifier/pass |悪意あるIR | verifier の assertion crash (#159732)、pass pipeline の DoS |
| vscode/node 資産 | mlir/utils/vscode | 依存の古いCVE (修正済) |

## 4. ローカル静的検査

- **未実施 (方法の限界)**: mlir/ は sparse 対象外。将来: sparse 拡大 (`sparse-checkout set mlir/include mlir/lib/IR mlir/lib/Parser`) 後に grep/semgrep、または OSS-Fuzz での result 確認。
- 既存の CVE 群は `mlir/lib/IR` と dialect 実装の null/型処理周辺 — 採用時に OSS-Fuzz での回帰確認を推奨。

## 5. 所見 (重大度付き)

| ID | 重大度 | 所見 | 緩和案 |
|---|---|---|---|
| ML-01 | Medium | 非信頼 `.mlir` の解析・verifier crash (公式非hardening + open issues) | 非信頼IRは隔離+timeout。Lang 側は信頼済みASTからのみIR生成 |
| ML-02 | Low | bytecode reader の解析面 | bytecode 入力は受けない (テキスト round-trip 方針) |
| ML-03 | Low | vscode/node 依存サプライチェーン | 修正済。部分的に使う場合のみ pin 確認 |
| ML-04 | Info | 過去 CVE 群は「patched」扱い | 上流追従 (リリース pin) |

## 6. 受け入れ条件の証拠

- [x] ライセンス: L2-02 と共通 (Apache-2.0 w/ exceptions)。vscode 依存の CVE 履歴を確認。
- [x] 既知脆弱性: CVE-2023-2993x 群 + open issues を公式/一次ソースで確認。公式非hardening position を記載。
- [x] SAST: 未実施を明記 + 将来手順を記載 (限界の正直な開示)。
- [x] 脅威モデル・重大度付き所見・緩和案あり。
