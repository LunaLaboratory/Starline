# Proxy remaining (suzume) — 完了報告と正確な制限

## 起点 / 検証

- worktree: `D:/Workspace/worktree/proxy-remaining`
- branch: `proxy-remaining` (起点 `fix/function-hoisting` @ `0ff2a43c`)
- 変更ファイル: `dev/bang-runtime/crates/starail-engine/src/{gc.rs,vm.rs}` (engine のみ)
- 検証: `cargo test` **484 passed / 0 failed** (baseline 479 + focused 5 件追加)。
  ビルドは D: の空き枯渇を避け `CARGO_TARGET_DIR=C:/Users/neko-/AppData/Local/Temp/opencode/starail-proxy-remaining-target` を使用。

## 実装内容

1. **function / array target の ownKeys**: `Reflect.ownKeys` / `Object.keys` / `Object.getOwnPropertyNames` が
   Function (`length`, `name`, `prototype` + static props/accessors) と Array (index + `length`) を列挙する。
   Proxy target が Function / Array のときも trap 省略時に同じ列挙へ委譲される。
2. **descriptor / 不変条件 tracking**: 組込み own data property
   (Function の `length` / `name` / `prototype`、Array の `length` / index) を
   `raw_has_own` / `raw_has_nonconfigurable` / `raw_is_nonwritable` / `raw_data_value` /
   `get_own_property_descriptor_raw` で扱い、`Object.defineProperty` の tracking フラグを優先する。
   これにより function / array target でも ownKeys / getOwnPropertyDescriptor の不変条件が発火する。
3. **construct の prototype 不変条件**: target の `prototype` が非 configurable かつ非 writable のデータプロパティなら、
   construct trap の戻り値は `SameValue(prototype)` でなければ TypeError (catch 可能)。
   trap が無い場合は `newTarget` を proxy 自身のまま target へ渡す。
   `alloc_this` は `Get(newTarget, "prototype")` で継承先を解決する (Proxy / 束縛関数を含む)。
4. **Reflect.apply / Reflect.construct / Function.prototype.bind**:
   - `Reflect.apply(target, thisArg, args)` は apply trap を経由し、呼出可能でない target は TypeError。
   - `Reflect.construct(target, args, newTarget)` は construct trap / newTarget を経由。
   - `f.bind(thisArg, ...args)` は target / this / 束縛引数 / prototype を保持する束縛関数を生成。
     呼出は apply trap を経由し、`new` では newTarget を元の target へ伝播する (`p.bind()` も OK)。

## 追加した focused tests (5 件)

`proxy_remaining_function_array_own_keys` /
`proxy_remaining_function_array_descriptors_and_ownkeys_invariants` /
`proxy_remaining_construct_prototype_invariant_and_new_target` /
`proxy_remaining_reflect_apply_and_bind` /
`proxy_remaining_reflect_construct_and_bound_new_target`

## 正確な制限 (未対応 / 近似)

1. 束縛関数は `length` / `name` を仕様どおり設定しない (保持フィールドは `prototype` のみ)。
2. Function の static symbol プロパティ / Array の独自文字列プロパティは tracking していない (Cell 構造に無い)。
3. construct の prototype 不変条件は SameValue 比較のみ。`MakeConstructor` 系の詳細規則や
   `prototype` が accessor の場合の扱いは未対応。
4. `Reflect.construct` / `Reflect.apply` の argumentsList は実配列のみ (一般 array-like は未対応)。
5. `Object.freeze` / `seal` は従来どおり実質 no-op に近い (array/function も依然として不完全)。
6. `function` / `array` の組込みプロパティの enumerable 等は固定値であり、
   `ToPropertyDescriptor` の全規則 (generic descriptor、accessor/data 混在) は未実装。
