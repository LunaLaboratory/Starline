# Starail ES2022 並列実装計画

- 作成: 2026/11/30 [amane](agents/list/amane.md)(v1)
- 基準: `integration-round2` @ `b03d059f`（runtime の最終意味統合は `5b520dae`）
- canonical cargo: **910 passed / 13 failed / 43 targets**
- Test262 round2: **3282 pass / 4805 fail / 3963 skip（実行 pass 率 40.6%）**
  - 測定基準は `a3720572` で、現行 HEAD の再評価ではない。
  - 4805 failures の内訳は ES2022 相当 ~3990、ES2023+ 709、runner/fixture 106。
- 判定: **ES2022 未達成**。

## 1. 完了済みの障害修正

- canonical テストの PowerShell/WSL 引用符ミスを `agents/temp/run_canonical.sh` で解消。
- identity 重複を branch 側で訂正:
  - `strict-eval-with`: `mizuho` → `shizuru`（tip `7c7c98f2`）
  - `async-await-remaining`: `kagetsu` → `sazanka`（tip `12a7f4c6`）
  - `proxy-remaining-conformance`: `kagetsu(v1)` を保持
- identity 改名時の `agents-log.md` CRLF→LF 巨大差分を復元し、branch 最終差分を縮小。
- integration 側 `agents-log.md` の10 snapshot 連結を整理し、291 unique sections を保持。
- `CHANGELOG.md` の UTF-8 BOM を除去。

## 2. 並列化の制約

- `vm.rs` と `gc.rs` が全 engine work package の共有ホットスポット。
- `gc.rs` は `Builtin` enum と `needs_receiver` / `is_proto_method` / `module` / `operation` の4 map を同期変更する必要がある。
- 低メモリ制約により `cargo -j 1`、`CARGO_BUILD_JOBS=1`、`DEBUG=0`、`INCREMENTAL=0` を維持。
- したがって **開発は並列、統合は直列**。10体以上を同じ branch で編集すると競合と再作業が増える。

## 3. フェーズ計画

### Phase 0: 基盤安定化（1–2営業日）

| 項目 | 担当 | 完了条件 |
|---|---|---|
| 未統合10 branch を integration spine へ順次統合 | 統合1 | 各 merge 後に対象テスト、最後に full cargo |
| identity 再登録の最終確認 | 統合1 | `shizuru` / `sazanka` / `kagetsu` が一意 |
| canonical baseline の再取得 | 統合1 | 正確な pass/fail 一覧を記録 |
| Test262 runner の fixture/include 方針を固定 | runner 1 | corpus revision・harness policy・skip 内訳を記録 |

統合順:

1. `modules-namespace-conformance`
2. `object-remaining-conformance`
3. `proxy-remaining-conformance`
4. `bigint-conformance`
5. `number-math-conformance`
6. `array-conformance-remaining`
7. `class-private-elements`
8. `async-await-remaining`（`sazanka`）
9. `typedarray-remaining-conformance`
10. rebased `strict-eval-with`（`shizuru`）
11. `test262-reeval-round2`（report-only、最後）

### Phase 1: 共通 object-model 基盤（2–3営業日、1体）

- global `Function` / `Function.prototype`
- builtin function の own `name` / `length` descriptor
- Map/Set/WeakMap/WeakSet/Number/BigInt prototype exposure
- `Symbol.prototype[@@toPrimitive]`
- 共通 `ToPropertyDescriptor` / descriptor flag 検証
- Object literal の `Object.prototype` fallback と null-prototype 境界

目的: Test262 の `undefined is not a function`、`Function is not defined`、descriptor 失敗をまとめて削減。survey 上の推定レバレッジは約900–1100 failures。

### Phase 2: 残実装（4–6営業日、同時6体）

| lane | 担当範囲 | 主な files | 目標 |
|---|---|---|---|
| A | Object/Reflect/Proxy descriptor・invariant | `vm.rs`, `gc.rs` | Object/Reflect/Proxy の残失敗を半減以下 |
| B | strict/eval/with、early errors、per-iteration env、completion locality | `parser.rs`, `compiler.rs`, `vm.rs` | ES2022 language semantics の系統的 early error |
| C | RegExp/String/UTF-16 | `vm.rs`, `jsstring.rs` | ES2022 RegExp/String の残失敗を大幅削減 |
| D | TypedArray/ArrayBuffer/DataView/Atomics | `vm.rs`, `gc.rs`, `shared_memory.rs` | ES2022 scope の receiver/detach/species を完了 |
| E | Promise/async/generator | `vm.rs`, `gc.rs` | thenable/species/async generator `yield*` を完了 |
| F | Test262 runner/harness | `scripts/`, `test262_harness.rs`, `run_file.rs` | fixture 解決、include prelude、async/module flag を改善 |

`fix/completion-control-flow` は旧 `bang-engine` 由来のため cherry-pick しない。`ClearPendingReturn` 相当を lane B で `starail-engine` に再実装する。`analysis/gen-throw` は superseded として統合しない。

### Phase 3: 統合・検証・監査（2–3営業日）

- lane A–F を integration spine へ直列統合。
- 各 merge で対象テストと cross-category regression。
- full `cargo test --no-fail-fast -j 1` を **0 failed** まで修正。
- Test262 を同一 corpus・同一 harness policy で11カテゴリ再実行。
- ES2023+ を KPI から分離し、ES2022 subset の pass/fail/skip を公開。
- `ES2022.md` と `agents/docs/es2022-audit.md` を更新。
- 別 subagent 2体で plan/result を監査。

## 4. 達成条件

1. identity 重複なし。
2. 未統合 branch をすべて統合。
3. full cargo: 0 failed。
4. ES2022 対象 Test262 subset の実行 pass 率 **95%以上**を目標。
5. runner/harness/fixture による偽失敗を分離。
6. 各機能に targeted Rust test と Test262 evidence。
7. 残る仕様偏差は `ES2022.md` に明記。
8. 監査2体の承認。

## 5. 所要時間と必要な subagent 数

### 推奨構成

- **同時6体の実装 subagent**（lane A–F）
- **監査2体**（Phase 3）
- 統合は親セッション1名が担当
- 延べ **8体**、ピーク **6体**

### 見積もり

| 同時実装数 | 想定所要時間 | 理由 |
|---:|---:|---|
| 3体 | 18–25営業日 | lane を順次実行、critical path が長い |
| 5体 | 12–18営業日 | 実装は並列だが統合待ちが発生 |
| **6体** | **10–15営業日** | lane A–F を並列化しても vm.rs 統合は直列 |
| 8体以上 | 8–12営業日（理論下限） | コンフリクト/再base/低メモリビルドで効果が頭打ち |

**推奨回答: 同時6体＋監査2体で、ES2022 達成までは10–15営業日。**
厳密な Test262 ES2022 subset 95% まで求める場合は、再評価と追加修正を含めて **12–18営業日** を上限見積もりにする。

## 6. 見積もりの前提

- 既存の未統合 branch は実装・個別テスト済み。
- runtime の新規大規模設計（新しい GC 方式、別 VM への置き換え）は行わない。
- Intl は ES2022 サブセットとして文書化された範囲を達成条件にする。
- Atomics のシングルスレッド近似は既存 deviation として明記する。
- Test262 corpus と harness policy を途中で変更しない。
- 各 lane は独自 worktree/target を持ち、親が統合順を管理する。
