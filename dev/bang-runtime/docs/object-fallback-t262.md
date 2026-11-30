# Object / prototype / Function Test262 部分集合と builtin 関数プロパティ (crash31-07)

- 担当: [crash31-07](../../../../agents/list/crash31-07.md) (v1)
- worktree / branch: `E:/starail/worktrees/crash31-07-object-fallback-t262` /
  `crash31/07-object-fallback-t262` (base `crash30/12-object-prototype-fallback` @ 01b11b7d)
- ビルド: `crash30_cargo_slot.sh` (flock) 経由、target
  `/mnt/e/starail-target-crash31-07-object-fallback-t262`、`cargo -j 1`。

## 実行した Test262 部分集合

- `test/built-ins/Object` (Object.prototype を含む)
- `test/built-ins/Function` (Function.prototype を含む)
- ランナー: `scripts/test262-object.sh` と、本タスクで追加した `scripts/test262-function.sh`。
- 判定方針は `scripts/test262-common.sh` の既定 (negative=エラー期待、
  assert/sta/compareArray/propertyHelper/detachArrayBuffer + $262 + assert.throws 対応、
  module/async と未知 include は skip)。

## baseline (base 01b11b7d と同一コードのビルドで計測)

| subset | pass | fail | skip |
|--------|-----:|-----:|------|
| Object | 1806 | 1521 | 84 |
| Function | 95 | 338 | 76 |

旧 `reports/reeval-20261130/test262-object.md` の Object は 480 pass / 1626 fail であり、
base の `effective_proto()` 修正で +1326 pass / -105 fail の改善が確認できた。

## ES2022 失敗分類 (baseline FAIL 行のキーワード分類)

| 分類 | Object | Function | 主な担当領域 |
|------|-------:|---------:|--------------|
| defineProperty セマンティクス | 536 | 0 | descriptor-flags / validation |
| descriptor / own-property flags | 225 | 2 | descriptor-flags / builtin-prototype-exposure |
| throw-type / negative 期待 | 133 | 67 | harness / strict / 例外型 |
| toStringTag / builtin tag | 64 | 2 | builtin tag 一般 |
| Function global / dynamic Function | 55 | 206 | crash30-11 (function-prototype) |
| builtin 関数プロパティアクセス | 54 | 6 | **本タスク** |
| その他の builtin / bind 表面 | 43 | 23 | 各 builtin 実装 |
| その他 | 411 | 32 | 混在 |

Function の失敗の 61% は `ReferenceError: Function is not defined` で、
これは crash30-11 が global `Function` / `Function.prototype` を導入することで解消する領域。
本タスクでは重複実装せず、概念的に連携 (自身の worktree は未編集) する。

## 本タスクの修正

base の `builtin_function_member()` は `Value::Builtin` / `Value::Method` に
Function/Object prototype 由来の読み取り表面を提供したが、通常の関数オブジェクトなら
可能な **own data property の代入** が `Cannot set property on Builtin(...)` で失敗していた。

1. `Builtin` に `Hash` を導出。
2. `Vm` に `builtin_own_props: HashMap<Builtin, BTreeMap<String, Value>>` を追加。
3. 既存の `builtin_own_data()` を拡張し、Builtin の user-defined own property を
   `(value, writable=true, enumerable=false, configurable=true)` として公開。
   これにより `raw_has_own` / descriptor / 不変条件チェックが追加配線なしで整合。
4. `builtin_function_member()` は own property を Function/Object prototype 表面より優先。
5. `set_member()` に `Value::Builtin` 分岐を追加。予約名
   (`call` / `apply` / `bind` / `name` / `length` / `constructor`) は読み取り専用として扱い、
   それ以外を side table へ格納 (sloppy は無視、strict は TypeError)。
6. `has_property()` / `delete_member()` も side table を参照し、読み取り・列挙・削除を整合。

## 境界・未対応

- `Value::Method` (receiver 束縛済み) への代入は従来どおり未対応 (base の Method 境界を維持)。
  `Value::Builtin` のみを対象にしたのは、receiver をキーにすると同一 builtin の別束縛へ
  プロパティが漏れるため。
- `own_property_keys` への user-defined 独自プロパティの反映は crash30-11 の
  builtin name/length descriptor 領域と重複するため本タスクでは扱わない。
  `hasOwnProperty` / `in` / 読み取り / 削除は動作する。
- null-prototype 境界 (`Object.create(null)` / `setPrototypeOf(o, null)`) は不変。

## 検証結果

- ビルド: `cargo build --example run_file` = BUILD_RC 0 (flock slot、専用 target)。
- focused: `cargo test -j 1 --test object_prototype_fallback` = **14 passed / 0 failed**
  (base の 9 件 + 本タスク 5 件)。
- 全テスト: `cargo test -j 1 --no-fail-fast` = **13 failed / 5 targets**、失敗内訳は
  date 8 / gc_stress 1 / object_reflect_conformance 1 / test262_harness 2 /
  typedarray_conformance 1 で、base 01b11b7d の既知 baseline と完全一致 (新規回帰なし)。
- Test262 再実行 (修正後バイナリ):

  | subset | baseline pass/fail/skip | post-fix pass/fail/skip |
  |--------|-------------------------|-------------------------|
  | Object | 1806 / 1521 / 84 | 1807 / 1520 / 84 |
  | Function | 95 / 338 / 76 | 95 / 338 / 76 |

  Object の +1/-1 は `Object/isFrozen/15.2.3.12-1-6.js` で、両バイナリで 3 回連続 rc=0 のため
  長時間実行中の一時的なタイムアウトによる揺らぎと判定。**本修正に起因する Test262 の増減はなし**。
  残存失敗の大部分は descriptor セマンティクスと global `Function` (crash30-11) に属し、
  本タスクの範囲外。修正自体は focused regression で動作を確認済み。

## 回帰テスト

`crates/starail-engine/tests/object_prototype_fallback.rs` に 5 件追加:
- builtin への代入 / 再代入 / 削除と `hasOwnProperty` / `in` の整合
- Object.prototype フォールバックより own property が優先されること
- builtin ごとに独立 (他 builtin や null-prototype オブジェクトへ漏れない)
- 予約名が読み取り専用であること
- null-prototype オブジェクトが builtin の独自プロパティを継承しないこと
