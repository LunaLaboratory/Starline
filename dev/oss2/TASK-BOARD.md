# TASK-BOARD (akatsuki / projects/software/oss2)

管理: [akatsuki](v1) Supervisor。方針: `agents/docs/LunaLabs-Agent-Supervisor-Operations.md`。
状態: `BACKLOG → READY → IN_PROGRESS → REVIEW → ACCEPTED` (+ BLOCKED / REJECTED)。
ユーザー指示 (2026-10-10): catalog §2 言語処理・コンパイラ の全OSSに対し 解析・分析・RE・評価・クリーンルームリライト・セキュリティテスト。全権委任。

## Wave 1 (2026-10-10 派遣)

**障害記録:** 初回18体同時起動は provider の rate limit で全滅 (成果物なし)。死んだエージェントも起動直後の一部作業が残存 (L2-01 rewrite に Cargo.toml+json.rs、L2-02 に Cargo.toml、llvm-project clone f0c6683 に正しい sparse set)。**方針変更: W は2体/波で再派遣、R/S は Supervisor が直接作成。**

| ID | OSS | R (解析/評価) | S (セキュリティ) | W (クリーンルーム) | 状態 |
|---|---|---|---|---|---|
| L2-01 | tree-sitter | ACCEPTED (Supervisor) | ACCEPTED (Supervisor) | **ACCEPTED** (tsmini: 40 tests 独立再検証) | **DONE** |
| L2-02 | LLVM | ACCEPTED (Supervisor) | ACCEPTED (Supervisor) | **ACCEPTED** (llvmmini: 272 tests 独立再検証) | **DONE** |
| L2-03 | MLIR | ACCEPTED (Supervisor) | ACCEPTED (Supervisor) | **ACCEPTED** (mlirmini: 67 tests 独立再検証) | **DONE** |
| L2-04 | Cranelift | ACCEPTED (Supervisor) | ACCEPTED (Supervisor) | **ACCEPTED** (cranemin: 58 tests 独立再検証) | **DONE** |
| L2-05 | SWC | ACCEPTED (Supervisor) | ACCEPTED (Supervisor) | **ACCEPTED** (swcmini: 80 tests 独立再検証) | **DONE** |
| L2-06 | Oxc | ACCEPTED (Supervisor) | ACCEPTED (Supervisor) | **ACCEPTED** (oxcmini: 110 tests 独立再検証) | **DONE** |

各タスク: `projects/software/oss2/tasks/<ID>/BRIEF.md`。共通規則 `projects/software/oss2/BRIEF-COMMON.md`。
サブエージェント規則: git操作禁止 (clone --depth 1 のみ)・自タスクDIR書込のみ・破壊操作禁止・外部への負荷/スキャン禁止。

## 後続予定 (ユーザー確認なく実施する範囲)

- Wave 1 成果の Supervisor 検証 → 受け入れ判定 (ACCEPTANCE-LOG.md)
- Wave 2 (分割 or 追加層): 採用候補の細部比較、評価の深掘り、OSS-REGISTER 更新。CometOS/Lang への採用判断はユーザー報告必須

## 注意

- L2-02 と L2-03 は clone (llvm-project) 共有可。他タスク間はファイル非共有。
- 本タスクの成果物が Lang/CometOS の中核に影響する判断 (採用・統合) は Supervisor がユーザーに確認してから記録する。
