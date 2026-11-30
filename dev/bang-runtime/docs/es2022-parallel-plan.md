# Starail ES2022 並列実装計画（改訂版）

- 作成: 2026/11/30 [amane](agents/list/amane.md)(v1)
- 基準: runtime の最終意味統合は `5b520dae`。full regression fixes は `d8852899`、以降は report/bookkeeping のみ。
- 現行 full Cargo regression: **1,283 passed / 0 failed / 70 test-result entries**（separate harness run を含む。lib 449/449、harness 12/12）。
- fresh Test262 raw core11: **5,434 pass / 3,832 fail / 2,784 skip**。
- fresh Test262 raw additional categories: **4,720 pass / 3,063 fail / 649 skip**。
- ES2022 in-scope の実行済み23カテゴリ重複除去: **9,562 pass / 5,682 fail / 2,333 skip / 17,577 total**。
  - pass/total **54.40%**、skip rate **13.27%**、manifest coverage **37.03%**（47,463件中）。
  - corpus `2a1ade303f72d3de80565c921d685222405c32ce`、manifest hash `f2cf3112654e1953761c5e33667bd612d10bbb4f324683f5d39f8e7935269e9e`。
  - negative は近似 policy、strict phase/error-class は未検証。runner artifact・fixture・strict-mode harness に blocker あり。
- 歴史的 Test262 round2: **3282 pass / 4805 fail / 3963 skip**（`a3720572` snapshot、policy 差あり。現行値と厳密比較しない）。
- 判定: **ES2022 未達成**。

## 1. 完了済みの障害修正

- canonical テストの PowerShell/WSL 引用符ミスを `agents/temp/run_canonical.sh` で解消。
- identity 重複を branch 側で訂正:
  - `strict-eval-with`: `mizuho` → `shizuru`（identity 修正 tip `7c7c98f2`、rebase 前）
  - `async-await-remaining`: `kagetsu` → `sazanka`（tip `12a7f4c6`）
  - `proxy-remaining-conformance`: `kagetsu(v1)` を保持
- identity 改名時の `agents-log.md` CRLF→LF 巨大差分を復元。
- integration 側 `agents-log.md` の10 snapshot 連結を整理し、291 unique sections を保持。
- `CHANGELOG.md` の UTF-8 BOM を除去。

## 2. スコープと測定規則

### ES2022 の範囲

- ECMA-262 ES2022 を達成対象とする。
- Intl/ECMA-402 は別ゲートとして管理する。
- ES2023+ の `findLast` / `toSorted` / `Object.groupBy` / RegExp `v` / Float16 などは KPI から除外する。
- Atomics は ES2022 に含まれるが、シングルスレッド近似の deviation を authoritative document に列挙し、許可された deviation 以外は pass を要求する。

### Test262 manifest

Phase 0 で以下を固定する。

1. corpus commit hash
2. harness policy version
3. `features:` frontmatter と `test/config/features.json` から生成した ES2022 per-test manifest
4. manifest hash
5. skip reason の per-test 一覧

### 合否判定

- 基本 KPI は **pass / total**。
- skip は **5%以下** を上限とし、各 skip に tracked runner gap の reason を要求する。
- timeout / crash / 非 JS error は pass に数えない。
- negative test は `phase` と error class を検証する。
- `assert.throws` は空の `expectedName` を pass に数えない。
- runner-attributable failure はゲート評価前にゼロへ寄せる。
- 同じ corpus・同じ harness policy・同じ manifest で再実行した結果だけを比較する。

## 3. 並列化の制約

- `vm.rs` と `gc.rs` が全 engine work package の共有ホットスポット。
- `gc.rs` は `Builtin` enum と `needs_receiver` / `is_proto_method` / `module` / `operation` の4 map を同期変更する。
- 低メモリ制約により `cargo -j 1`、`CARGO_BUILD_JOBS=1`、`DEBUG=0`、`INCREMENTAL=0` を維持。
- Test262 は11カテゴリを逐次実行し、cargo/rustc を並列化しない。
- したがって **編集は並列、統合と verification は直列**。8体以上を追加しても verification がボトルネックになる。

## 4. フェーズ計画

### Phase 0: baseline、runner 硬化、統合基盤（5–8営業日）

| 項目 | 担当 | 完了条件 |
|---|---|---|
| 現行 HEAD で canonical cargo と Test262 を再取得 | 統合/verification | 正確な pass/fail/skip と failing test 一覧 |
| fixture/include/negative/detach/realm を修正し、その後 ES2022 manifest / corpus / harness policy を固定 | runner | manifest hash と skip 一覧を公開。freeze 後の harness policy 変更は禁止 |
| 未統合10 semantics branch を順次統合 | 統合 | 各 merge 後に対象テスト、最後に full cargo |
| 各 merge の append-only log conflict を解消 | 統合 | 両側のユニークな `##` section を保持。既存行の上書き/削除なし |
| identity 再登録の最終確認 | 統合 | `shizuru` / `sazanka` / `kagetsu` が一意 |
| canonical 13 failures を担当 lane へ割当 | 統合 | Date/gc_stress/object_reflect/test262_harness/typedarray の owner を明記 |

統合順:

1. `modules-namespace-conformance`
2. `object-remaining-conformance`
3. `proxy-remaining-conformance`
4. `bigint-conformance`
5. `number-math-conformance`
6. `array-conformance-remaining`（`vm.rs` の code conflict を手動解消し、full cargo 後に次へ）
7. `class-private-elements`
8. `async-await-remaining`（`sazanka`）
9. `typedarray-remaining-conformance`
10. `strict-eval-with` を現行 spine へ rebase → conflict 解消 → 対象テスト/full cargo → merge（`shizuru`、tip は rebase で変化）
11. `test262-reeval-round2`（report-only、最後）

各 merge の log conflict は、両側の `##` section を抽出してユニークなものだけを保持する。既存行の上書き・削除はせず、conflict 解消自体を1コミットとして記録する。`agents-log.md` / `cmdlog.md` / `CHANGELOG.md` / `agentslist.md` は全 merge で競合する前提で時間を確保する。

### Phase 1: 共通 object-model 基盤（2–3営業日、1体）

- global `Function` / `Function.prototype`
- builtin function の own `name` / `length` descriptor
- 既存 Map/Set/WeakMap/WeakSet/Number/BigInt prototype の method exposure と flag 修正
- `Symbol.prototype[@@toPrimitive]`
- 共通 `ToPropertyDescriptor` / descriptor flag 検証
- Object literal の `Object.prototype` fallback と null-prototype 境界

注意: Map/Set/BigInt の実装自体は既存 branch に存在するため、ここでは「未実装の実装」ではなく「prototype/descriptor の共通基盤」を対象とする。失敗削減数は現行 baseline 再測定後に確定する。

Phase 1 は6 lane 用の実装 agent のうち1体を再利用し、Phase 1 を完了・統合してから lane A を開始する。lane A は Phase 1 の `ToPropertyDescriptor` / descriptor helper を利用し、重複実装しない。

### Phase 2: 残実装（8–15営業日、同時6体）

| lane | 担当範囲 | 主な files | 目標 |
|---|---|---|---|
| A | Object/Reflect/Proxy descriptor・invariant、object_reflect canonical failure | `vm.rs`, `gc.rs` | ES2022 Object/Reflect/Proxy を manifest 範囲で完了 |
| B | strict/eval/with、early errors、per-iteration env、completion locality | `parser.rs`, `compiler.rs`, `vm.rs` | ES2022 language semantics と early error を完了 |
| C | RegExp/String/UTF-16 | `vm.rs`, `jsstring.rs` | ES2022 RegExp/String を manifest 範囲で完了 |
| D | TypedArray/ArrayBuffer/DataView/Atomics/Date、typedarray canonical failure | `vm.rs`, `gc.rs`, `shared_memory.rs`, `date.rs` | ES2022 scope と canonical failure を解消 |
| E | Promise/async/generator/GC、gc_stress の date 回帰を含む GC failure | `vm.rs`, `gc.rs` | thenable/species/async generator/GC を完了 |
| F | freeze 後の Test262 runner 保守、test262_harness canonical failure | `scripts/`, `test262_harness.rs`, `run_file.rs` | policy を変えずに harness 不具合と報告分類を修正 |

補足:

- `fix/completion-control-flow` は旧 `bang-engine` 由来のため cherry-pick しない。`ClearPendingReturn` 相当を lane B で `starail-engine` に再実装する。
- `analysis/gen-throw` は superseded として統合しない。
- Iterator helpers の algorithm は ES2025 として除外するが、その基盤となる ES2022 iterator protocol の gap は lane B/E で修正する。
- Intl は lane 外の ECMA-402 別計画とする。

### Phase 3: 統合・検証・監査（5–10営業日）

- lane A–F を integration spine へ直列統合。
- 各 merge で対象テストと cross-category regression。
- full `cargo test --no-fail-fast -j 1` を **0 failed** まで修正。
- Test262 を固定 manifest/corpus/harness policy で再実行。
- `pass/total`、skip 率、runner-attributable failure を公開。
- `ES2022.md` と `agents/docs/es2022-audit.md` を更新。
- 監査2体は Phase 1 から並行参加し、Phase 3 で最終承認する。

## 5. 達成条件

1. identity 重複なし。
2. 未統合 semantics branch をすべて統合。
3. full cargo: 0 failed。
4. frozen ES2022 manifest 上で **pass/total 95%以上**。
5. skip 率5%以下、各 skip に tracked reason。
6. runner-attributable failure ゼロ。
7. negative test の phase/error class と `assert.throws` が正しく評価される。
8. 各機能に targeted Rust test と Test262 evidence。
9. Intl は ES2022 gate から分離。
10. Atomics の deviation を authoritative document に列挙。
11. 監査2体の承認。

## 6. 所要時間と必要な subagent 数

### 推奨構成

- **同時6体の実装 subagent**（lane A–F）
- **監査2体**（Phase 1 から並行）
- 統合/verification は親セッション1名
- 延べ **8体**、ピーク **6体**（Phase 1 の1体は lane A–F の1体を再利用）
- verification の実効並列度は **1–2**

### 見積もり

| 範囲 | 達成内容 | 所要時間 |
|---|---|---:|
| Descope | 10 branch 統合 + lane 実装、canonical 改善、残 deviation 文書化 | **18–28営業日** |
| **ES2022 達成（6体・推奨）** | full cargo 0 failed + frozen manifest pass/total 95% + skip cap + runner zero + 監査 | **35–60営業日** |
| 30体・分割なし | 細分化された実装/test/runner/docs を並列化。ただし vm.rs/gc.rs 統合と verification は直列 | **30–50営業日（高競合時は60日超、非推奨）** |
| 30体・vm/gc 分割あり | behavior-preserving な domain module 分割を10–20営業日で実施後、domain lane を並列化 | **35–60営業日（競合は減るが verification は直列）** |
| Best realistic | 共通基盤が早期に効き、rebase/log conflict/再評価が短縮 | **30–45営業日** |

**推奨回答: 同時6実装＋監査2で、ES2022 達成までは35–60営業日（約7–12週間）。**
95% KPI と full cargo 0 failed を descope する場合は18–28営業日。

並列数30の場合は、理論上の単純比例では7–12営業日になるが、`vm.rs` / `gc.rs` の共有編集、rebase/log conflict、低メモリ cargo、Test262 逐次実行が critical path のため、現実的には **30–50営業日**。競合が悪化すると60営業日を超え得る。

`vm.rs` / `gc.rs` を domain 別 module に分割する場合は、behavior-preserving な再構成に10–20営業日を要し、分割込みで **35–60営業日**。公開 interface を維持し、full cargo 0 failed と既存 Test262 の回帰なしを完了条件とする。6体で進める場合は全面分割が達成を遅らせるため非推奨。詳細は `vm-gc-modularization.md` を参照。

## 7. 見積もりの前提

- 既存の未統合 branch は実装・個別テスト済み。
- runtime の新規大規模設計（新しい GC 方式、別 VM への置き換え）は行わない。
- Test262 corpus/harness/manifest は Phase 0 で固定し、途中で変更しない。
- 各 lane は独自 worktree/target を持ち、親が統合順と verification を管理する。
- Intl は別計画、Atomics は deviation manifest 付きで管理する。
- 見積もりは wall-clock measurement ではなく、既存ログの逐次実行方針と critical path に基づく推定である。
