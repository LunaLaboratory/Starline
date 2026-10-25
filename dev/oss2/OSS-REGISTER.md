# OSS-REGISTER (akatsuki / projects/software/oss2)

方針: `agents/docs/LunaLabs-Agent-Supervisor-Operations.md` §13 に基づく OSS 台帳。
Wave 1 対象: catalog §2 (言語処理・コンパイラ)。ライセンス・SHA の確定は各 S/R ファセットの検証結果を Supervisor が転記する。

| # | OSS | URL | 用途候補 (catalog) | 層 (評価予定) | ライセンス (要検証) | 確認日 | 採否 | 根拠/担当 |
|---|---|---|---|---|---|---|---|---|
| 1 | tree-sitter | https://github.com/tree-sitter/tree-sitter | 構文ハイライト・エディタ連携・構文解析ツール | 増分parse/CST/query | **MIT** (確定: LICENSE原本 2018 Max Brunsfeld。unicode=ICU派生物) | 2026-10-11 clone 88b2146 | 審査中 → 部分判定: R=受入 / S=受入 (W は subagent 継続中) | L2-01 |
| 2 | LLVM | https://github.com/llvm/llvm-project | Lang バックエンド候補の調査 | IR/opt/codegen/JIT | **Apache-2.0 w/ LLVM Exceptions** (LICENSE.TXT原本確認) | 2026-10-10 clone f0c6683 | 審査中 → R/S 受入 (W は subagent 継続中) | L2-02 |
| 3 | MLIR | https://github.com/llvm/llvm-project/tree/main/mlir | 複数バックエンド・高水準IR | multi-level IR/dialect | Apache-2.0 w/ LLVM-exception (要検証) | 2026-10-10 | 審査中 | L2-03 |
| 4 | Cranelift | https://github.com/bytecodealliance/wasmtime/tree/main/cranelift | Lang のコンパイル/JIT比較 | codegen backend | Apache-2.0 (要検証) | 2026-10-10 | 審査中 | L2-04 |
| 5 | SWC | https://github.com/swc-project/swc | JS/TSランタイム周辺ツール評価 | parser/transform/codegen | Apache-2.0 (要検証) | 2026-10-10 | 審査中 | L2-05 |
| 6 | Oxc | https://github.com/oxc-project/oxc | パーサ/リンター/変換の比較 | arena/parser/linter | MIT (要検証) | 2026-10-10 | 審査中 | L2-06 |

## 確定転記 (2026-10-11、R/S 受入時に判明した事実)

| OSS | ライセンス確定 | 確認方法 |
|---|---|---|
| tree-sitter | MIT | clone LICENSE 原本 |
| LLVM | Apache-2.0 w/ LLVM Exceptions | clone LICENSE.TXT 原本 |
| MLIR | Apache-2.0 w/ LLVM Exceptions | LLVM と同一 (subproject) |
| Cranelift | Apache-2.0 / MIT デュアル | wasmtime repo root LICENSE |
| SWC | Apache-2.0 | swc repo root LICENSE |
| Oxc | MIT | oxc repo root LICENSE |

## clean-room 再実装 (W) 突合 (Supervisor 独立検証済み)

| OSS | crate | 場所 | テスト (独立再検証) |
|---|---|---|---|
| tree-sitter | tsmini | projects/software/oss2/tasks/L2-01-tree-sitter/rewrite/ | 40 passed |
| LLVM | llvmmini | projects/software/oss2/tasks/L2-02-llvm/rewrite/ | 272 passed |
| MLIR | mlirmini | projects/software/oss2/tasks/L2-03-mlir/rewrite/ | 67 passed |
| Oxc | oxcmini | projects/software/oss2/tasks/L2-06-oxc/rewrite/ | 110 passed |
| SWC | swcmini | projects/software/oss2/tasks/L2-05-swc/rewrite/ | 80 passed |
| Cranelift | cranemin | projects/software/oss2/tasks/L2-04-cranelift/rewrite/ | 検証待ち |

## 運用

- ライセンスは S ファセットの SECURITY.md (LICENSE原文確認) を一次資料として確定転記。
- 採用判断 (採用/ラッパー/フォーク/クリーンルーム/独自) は R の ANALYSIS.md の提案を Supervisor がユーザー報告時に提示。
- サブコンポーネント・配布物・依存まで確認 (方針 §5.3, §7)。
