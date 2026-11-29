# Starail crash30 並列試験運用計画

- 作成: 2026/11/30 [amane](agents/list/amane.md)(v1)
- base: `integration-round2` @ `838c0511`
- 目的: 30 subagent の同時編集を試験運用し、branch 数・commit 数・競合数・build slot 待ち時間を測定する。
- これは ES2022 達成宣言ではない。結果は親が検証し、統合可否を判断する。

## 1. 運用方式

- 30個の独立 worktree / branch を親が事前作成する。
- 各 agent は指定された worktree のみを編集する。
- identity は `crash30-01` 〜 `crash30-30` を固定し、重複させない。
- cargo / rustc / go は全 agent が共通 build slot を経由する。
- build slot は WSL `/tmp/starail-crash30-cargo.lock` の `flock`。
- 低メモリ設定を強制する:
  - `CARGO_BUILD_JOBS=1`
  - `CARGO_PROFILE_DEV_DEBUG=0`
  - `CARGO_INCREMENTAL=0`
  - `cargo -j 1`
- target は worktree ごとに一意:
  - `/mnt/e/starail-target-crash30-NN`
- push 禁止。破壊的コマンド禁止。共有ログは追記のみ。

## 2. build slot の使い方

```bash
CARGO_TARGET_DIR=/mnt/e/starail-target-crash30-NN \
  bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh \
  cargo test -j 1 --test <suite>
```

slot 待ち中は編集・解析を続けてよい。cargo を slot なしで実行しない。

## 3. 30 tasks

| ID | branch/worktree suffix | 担当 |
|---:|---|---|
| 01 | modules-namespace | pending branch を現行 base へ rebase/merge preview |
| 02 | object-remaining | pending branch を現行 base へ rebase/merge preview |
| 03 | proxy-remaining | pending branch を現行 base へ rebase/merge preview |
| 04 | bigint | pending branch を現行 base へ rebase/merge preview |
| 05 | number-math | pending branch を現行 base へ rebase/merge preview |
| 06 | array-remaining | pending branch を現行 base へ rebase/merge preview |
| 07 | class-private | pending branch を現行 base へ rebase/merge preview |
| 08 | async-await | pending branch を現行 base へ rebase/merge preview |
| 09 | typedarray-remaining | pending branch を現行 base へ rebase/merge preview |
| 10 | strict-eval | pending branch を現行 base へ rebase/merge preview |
| 11 | function-prototype | global Function / builtin name-length / prototype exposure |
| 12 | object-prototype-fallback | Object literal fallback / null-prototype 境界 |
| 13 | collection-prototype | Map/Set/Weak* prototype method exposure |
| 14 | symbol-toprimitive | Symbol @@toPrimitive / legacy string key isolation |
| 15 | regexp-residual | RegExp ES2022 residual semantics |
| 16 | string-utf16 | String UTF-16 coercion / descriptor residual |
| 17 | promise-capability | Promise capability / combinator ordering residual |
| 18 | async-generator | async generator yield* async iterable / auto-await |
| 19 | iterator-protocol | generic for-of / iterator closing residual |
| 20 | gc-builtin-split | gc.rs Builtin metadata の domain 分割 spike |
| 21 | vm-property-split | vm.rs property/object 抽出 spike |
| 22 | completion-locality | completion locality / ClearPendingReturn 再実装 |
| 23 | date-canonical | canonical date 8 failures を修正 |
| 24 | gc-date-regression | gc_stress date stale idx / GC root 修正 |
| 25 | typedarray-subclass | TypedArray subclass receiver / SAB grow view tracking |
| 26 | atomics-deviation | Atomics deviation document 統一と Rust tests |
| 27 | gc-side-tables | GC side-table sweep / completed generator eviction |
| 28 | t262-manifest-negative | ES2022 manifest 生成 / negative phase-error class |
| 29 | t262-fixtures-async | module fixture 解決 / async include prelude |
| 30 | t262-detach-realm | effective detach / realm separation / runner classification |

## 4. 各 agent の成果物

- 指定 branch に1コミット以上。
- 新規/修正テスト、または読み取り専用の場合は再現手順と分類。
- `agents/docs/cmdlog.md` / `agents-log.md` / `CHANGELOG.md` へ追記。
- 実行した cargo コマンドと結果を正確に記録。
- 他 worktree を編集しない。push しない。

## 5. 親の継続手順

ユーザーが「継続」を送るたびに、親は以下を繰り返す。

1. 完了した background result を確認。
2. 各 branch の commit / diff / test 結果を確認。
3. build slot を使って統合候補を検証。
4. 成功したものを integration spine へ直列統合。
5. 失敗・競合・blocked を記録し、次の agent を再割当。
6. canonical cargo と Test262 を再評価。
7. 進捗を `agents-log.md` に追記して commit。

## 6. 成功指標

- 30 branch が作成され、全 agent が起動。
- cargo が同時に2つ以上走っていない記録。
- 各 branch が commit または blocked reason を持つ。
- 統合候補のうち何件が conflict なく統合できるか。
- 30並列の実効編集速度と verification 待ち時間を記録。
- ES2022 達成率はこの試験だけでは宣言しない。
