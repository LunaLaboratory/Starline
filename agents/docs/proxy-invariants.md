# Proxy invariants (proxy-invariants) — 完了報告と正確な制限

## 起点 / 検証

- worktree: `D:/Workspace/worktree/proxy-invariants`
- branch: `proxy-invariants` (起点 `fix/function-hoisting` @ `18ce317d`)
- 変更ファイル: `dev/bang-runtime/crates/starail-engine/src/vm.rs` (engine のみ)
- 検証: `cargo test` **420 passed / 0 failed** (unit 311 + integration 109)。
  baseline は 408 passed (unit 299)。focused test を **12 件追加**。
  `cargo clippy --lib` は warning のみ (既存)。新規の warning/error はなし。
- ビルドは D: の空き枯渇を避けるため `CARGO_TARGET_DIR=C:/Users/neko-/AppData/Local/Temp/opencode/starail-proxy-invariants-target` を使用。

## 実装した不変条件

- **[[Get]]**: 非 configurable かつ非 writable な own データプロパティは `SameValue(実際の値)` を返す必要がある。違反は catch 可能な TypeError。非 configurable accessor で getter 未定義の場合は undefined のみ許可。
- **[[Set]]**: 非 configurable / 非 writable データは同じ値のときだけ `true` を許可。非 configurable accessor で setter 未定義のときは `true` を許可しない。trap が falsy を返した場合の strict 時 TypeError も ToBoolean 判定に統一。
- **[[Has]]**: 非 configurable own プロパティ、または非拡張 target の own プロパティを `false` と報告したら TypeError。
- **[[Delete]]**: 非 configurable own プロパティを `true` (削除成功) と報告したら TypeError。
- **[[OwnPropertyKeys]]**: 戻り値要素が String/Symbol 以外なら TypeError、重複 (SameValue) なら TypeError。非 configurable own (Symbol / accessor を含む) の必須包含、非拡張 target の完全一致を検査。target のキー列挙に accessor / symbol accessor キーを含めるよう修正。
- **[[GetOwnProperty]]**: 非 configurable を隠す既存チェックに加え、非拡張 target に存在しないプロパティを報告不可、configurable:true への昇格不可、非 writable データの writable:true / 値変更不可、非 configurable accessor の get/set 改変不可を追加。
- **[[DefineOwnProperty]]**: 非拡張・非 configurable の既存チェックに加え、非 writable データの writable 化 / 値変更、setter 未定義アクセッサへの set 指定を拒否。
- **属性追跡の拡張**: `nonwritable_props`、`nonconfigurable_syms`、`nonwritable_syms` を追加。`Object.defineProperty` / `Reflect.defineProperty` / `defineProperty` trap 経由で設定し、通常の `[[Set]]` でも非 writable を尊重するよう修正 (不変条件 comparison の実際値がズレないようにするため)。
- **p.call / p.apply**: `FuncCall` / `FuncApply` メソッドを「メソッドが見つかった関数」ではなく **receiver** に束縛するよう変更。Proxy 経由 (`p.call(...)`, `p.apply(...)`) で apply trap が正しい `thisArg` と引数を受け取る。直接 `p(...)` は `this=undefined` で apply trap へ渡る。

## 正確な制限 (未対応 / 近似)

1. 属性追跡は `Value::Obj` (Symbol は Obj のみ) に限定。関数の静的プロパティ (`func_props` / `func_accessors`) と組込みの非 configurable プロパティ (`length` / `name` / Array の `length` / RegExp `lastIndex` 等) は tracking set に登録されないため、それらを target にした不変条件は発火しない。
2. `Object.freeze` / `seal` は従来どおり no-op。freeze 済み target の非 writable / 非 configurable 不変条件は効かない。
3. descriptor 検証は主要ケースのみ。`ValidateAndApplyPropertyDescriptor` の全規則 (enumerable 不変、generic descriptor、`ToPropertyDescriptor` の例外、accessor/data 混在の詳細) は未実装。trap 戻り値が object / undefined 以外のときの TypeError は既存動作。
4. `defineProperty` trap の不変条件も上記と同じ範囲 (非拡張・非 configurable・非 writable の主要ケースのみ)。
5. `ownKeys` は `heap.as_array` しか受け付けない (`CreateListFromArrayLike` 非対応)。非拡張 target の完全一致は target 側 `own_keys` の網羅性に依存し、Function / Array target のキー列挙が不完全 (Obj のみ) なためそこは不正確。
6. `same_value` は NaN / ±0 / Symbol / Builtin 等を扱うが、`Value::Method` や BigInt と Number の相互比較などは SameValue 仕様どおりではない。
7. `Proxy(target, handler)` は target が callable / constructor かを生成時に検査していない (既存制限)。`construct` trap の不変条件は「戻り値が object」のみで、prototype 継承不変は未対応。
8. 直接 `p()` の `thisArg` は常に `undefined` (sloppy mode の globalThis box なし)。`Reflect.apply` / `Function.prototype.bind` / `new p` の newTarget 伝播は既存実装のまま。
9. revoked proxy は trap 経路で catch 可能な TypeError を投げるが、JSON.stringify 等の別経路は従来の拒否動作のまま。
10. 素の object に対する `symbol in obj` は `has_property` が Symbol を `Symbol(id)` 文字列へ変換するため不正確 (pre-existing)。proxy の `has` trap には生の Symbol 値が渡り、不変条件チェックも生の値で行う。
11. `get_own_property_descriptor_raw` は追跡済み属性以外を既定 `writable/enumerable/configurable: true` とみなす (組込みプロパティの実属性を反映しない)。
12. 通常の `[[Set]]` で非 writable プロパティに値を書き込めないようにしたため、「configurable: true & writable: false のプロパティを `writable: true` に変えて同時に値を更新する」ような再定義は未対応 (track 済みフラグが先に効く)。今回追加したテスト範囲では影響なし。

## 追加した focused tests (12 件)

`proxy_get_invariant_nonconfigurable_nonwritable` / `proxy_nonwritable_assignment_does_not_desync_invariant` / `proxy_set_invariant_nonconfigurable_nonwritable` / `proxy_has_invariant` / `proxy_delete_property_invariant` / `proxy_own_keys_duplicates_and_symbol_invariant` / `proxy_own_keys_nonconfigurable_accessor_invariant` / `proxy_descriptor_invariants` / `proxy_accessor_get_set_invariants` / `proxy_symbol_get_invariant` / `proxy_define_property_invariant` / `proxy_call_and_apply_route_through_apply_trap`
