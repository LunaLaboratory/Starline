# Test262 Object/Reflect 適合レポート (crash31-01)

- 作業者: [crash31-01](../../../agents/list/crash31-01.md)(v1)
- worktree / branch: `E:/starail/worktrees/crash31-01-object-t262` / `crash31/01-object-t262`
- base: `crash30/02-object-remaining` @ `1bd4c394`
- 固有 target: `/mnt/e/starail-target-crash31-01-object-t262`
- runner: `dev/bang-runtime/scripts/test262-object.sh` / `test262-reflect.sh`
  (`T262_NO_BUILD=1`, `TEST262_DIR=/mnt/d/test262`, `T262_TIMEOUT=10`)
- cargo/rustc: 全て `/mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh` 経由

## ベースライン (修正前)

| category | pass | fail | skip |
|----------|------|------|------|
| Reflect | 41 | 49 | 63 |
| Object | 1567 | 1760 | 84 |

旧レポート (`reports/test262-object.md`, 2026/11/29) は 447 / 1659 / 1305 だった。
今回は `/mnt/d/test262` と更新済みハーネスを使用するため単純比較は不可。

Object 失敗のサブツリー内訳 (上位): `defineProperty` 677、`defineProperties` 308、
`create` 196、`prototype` 186、`getOwnPropertyDescriptor` 142、`assign` 22、
`getPrototypeOf` 22、`seal` 20、`preventExtensions` 19、`hasOwn` 18、`freeze` 17。
`groupBy` 6 件は ES2024 のため対象外。

## 失敗分類 (ES2022 観点)

### A. 暗黙の Object.prototype 継承が欠落 (最も効果が高い)

`Object.getPrototypeOf({}) === Object.prototype` は真なのに、
`o.hasOwnProperty` / `o.toString` / `o.valueOf` が `undefined`、
`"hasOwnProperty" in o` が `false` だった。
ベースラインの Object 失敗 1760 件中 684 件が
`TypeError: undefined is not a function` で、その内訳は defineProperty 343 /
create 133 / prototype 91 / defineProperties 84 と、継承メソッド
(`isPrototypeOf` / `propertyIsEnumerable` 等) を呼ぶテストに集中していた。
原因は `get_member_recv` / `has_property` / `set_member` のプロトタイプ走査が
`declared_proto()` (明示設定済み per-instance proto) のみを見ており、
未設定時に暗黙の `Object.prototype` へフォールバックしていなかったこと。
旧レポートの Object 失敗 1659 件のうち 921 件が
`TypeError: undefined is not a function` であり、大部分がこの欠落に起因する。

### B. Reflect 各メソッドの引数型チェック欠落 (約 14 件)

`Reflect.get` / `set` / `has` / `deleteProperty` / `ownKeys` / `defineProperty` /
`setPrototypeOf` が非 Object target で TypeError を投げていなかった。
ES2022 ではいずれも TypeError。

### C. Reflect.set の receiver 意味論欠落 (約 6 件)

第 4 引数 receiver を無視し target を直接更新していた。
`Reflect.set(target, p, v, receiver)` は target.[[Set]](p, v, receiver) であり、
継承 data descriptor なら receiver 側に `[DefineOwnProperty]` する。
また setter 呼び出し時の `this` が receiver でなかった。
さらに失敗時に `false` を返すべき箇所で `Ok(())` を返していた。

### D. OrdinarySetPrototypeOf の SameValue(current) (1 件)

`Reflect.setPrototypeOf(o, Object.prototype)` が拡張不可オブジェクトに対して
`false` を返していた。ES2022 step 3 は SameValue(V, current) なら
拡張性チェックより前に `true` を返す。

### E. ToPropertyKey の abrupt 伝播 (約 5 件)

Reflect のキー引数を `ToPropertyKey` せず生のまま渡していたため、
`toString` が throw するキーオブジェクトの例外が伝播しなかった。

### F. Proxy trap 内の例外が `false` に化ける (ブロッカー、約 7 件)

`new Proxy({}, {has(){ throw new Test262Error(); }})` に対して
`Reflect.has(p, 'x')` を呼ぶと、外側の catch で `typeof e === 'boolean'`、`e === false`
になる。trap 内で投げた JS 例外が正しく伝播していない。
`return-abrupt-from-*` 系の失敗はこれに集約される。今回の担当範囲
(記述子/プロトタイプ/Object 意味論) 外のため未修正。

### G. ハーネス `assert.throws` の Test262Error 判定 (ブロッカー、横断的)

生成 prelude の `__t262_ctorName` が thrown 値 (文字列) の
`constructor.name` を先に読むため `StringCtor` と判定し、
`typeof thrown === 'string'` の Test262Error 判定に到達しない。
`assert.throws(Test262Error, ...)` がことごとく
"Expected a Test262Error but got a String" になる。
ランナー/ハーネス互換の担当範囲のため未修正 (ベースライン/最終で同一条件)。

### H. ES2022 対象外

`Object.groupBy` (ES2024) 等はスコープ外。

## 実装した修正

1. `lookup_proto()` を追加: `declared_proto()` が無い場合は組み込み
   `Object.prototype` を返す (Object.prototype 自身では無限再帰を避け None)。
   `get_member_recv` (文字列/シンボル) / `has_property` / `set_member` の
   プロトタイプ走査を差し替えた。
2. `set_prototype_of()` に ES2022 step 3 (SameValue(V, current) → true) を追加。
3. `reflect_set_value()` を追加し `Reflect.set` を ES2022 [[Set]] に準拠させた
   (receiver 経由の DefineOwnProperty / CreateDataProperty、setter の this、
   非 writable 時的 false、Proxy set trap への receiver 受け渡し)。
4. Reflect 各 builtin に非 Object target の TypeError、ToPropertyKey、
   `Reflect.setPrototypeOf` の proto 型チェックを追加。

## Rust 回帰テスト

`crates/starail-engine/tests/object_t262_semantics.rs` (8 tests):

- `object_literals_inherit_object_prototype_methods`
- `object_literals_inherit_object_prototype_symbols_and_setters`
- `reflect_set_uses_receiver_instead_of_target`
- `reflect_set_returns_false_for_nonwritable_properties_and_receivers`
- `reflect_set_calls_inherited_setter_with_receiver_as_this`
- `reflect_set_prototype_of_returns_true_for_current_prototype`
- `reflect_methods_throw_type_error_for_non_object_target`
- `reflect_methods_apply_to_property_key_conversion`

## 検証結果

低メモリ設定 (CARGO_BUILD_JOBS=1 / CARGO_PROFILE_DEV_DEBUG=0 / CARGO_INCREMENTAL=0 /
`cargo -j 1`、専用 target `/mnt/e/starail-target-crash31-01-object-t262`)。

### Test262 (同条件・同ディレクトリでベースライン再実行)

| category | baseline pass/fail/skip | final pass/fail/skip | delta pass |
|----------|-------------------------|----------------------|------------|
| Reflect | 41 / 49 / 63 | 68 / 22 / 63 | **+27** |
| Object | 1567 / 1760 / 84 | 1989 / 1338 / 84 | **+422** |

- Reflect: fixed 27 / new fail 0。主な解消は引数 TypeError (13)、
  Reflect.set receiver (6)、setPrototypeOf (5)、return-boolean / delete 等。
- Object: 中間計測では fixed 421 / new fail 1 だった。新規回帰は
  `Object/prototype/setPrototypeOf-with-different-values.js` で、
  `raw_proto(Object.prototype)` が自身を返していたため
  SameValue(current) 判定が誤っていた。Object.prototype 自身の [[Prototype]] を
  null とする修正で解消し、追加で `Object/prototype/proto.js` も pass に。
  修正後の確認実行 (Object/prototype + Reflect) は fixed 2 / new fail 0。
- skip 数は不変 (harness 84 / 63)。

### Rust 回帰

`tests/object_t262_semantics.rs` 9 件を追加。最終実行で 9 passed / 0 failed。
併せて `object_create_prototypes` 17、`object_es2022_conformance` 19、
`object_reflect_conformance` 20、`descriptor_validation` 13、`descriptor_flags` 11、
`builtin_prototype_exposure` 10 もすべて green (合計 99 passed / 0 failed)。
既存 `object_create_prototypes::get_and_set_prototype_of_return_contract` は
ES2022 に反する期待値 (Reflect.setPrototypeOf が false を返す) だったため、
TypeError を期待するよう修正した。
