# WeakMap / WeakSet 実装 (branch `weak-collections`)

[tsuyu](agents/list/tsuyu.md) が `fix/function-hoisting` (@18ce317d) から作成した
worktree `D:/Workspace/worktree/weak-collections` / branch `weak-collections` の実装記録。

## 実装したもの

- グローバル `WeakMap` / `WeakSet` (呼出形・`new` 形とも生成オブジェクトを返す)。
- `WeakMap.prototype`: `get(key)` / `set(key, value)` / `has(key)` / `delete(key)`
  - `set` は自身 (collection) を返す。
  - `delete` は削除できたか `boolean` を返す。
- `WeakSet.prototype`: `add(key)` / `has(key)` / `delete(key)`
  - `add` は自身 (collection) を返す。
- キーは **object identity** (heap idx): `Value::Obj` / `Value::Arr` / `Value::Func` / `Value::Proxy`。
  同じ object なら等価、別 object は別キー。値は任意の型 (object 自我参照も可)。
- ストアは VM 側の `weakmap_data` / `weakset_data` (collection idx -> key idx -> value / key idx 集合)。
- `get_member_recv` が collection を検出して receiver 束縛済み `Value::Method` を返す。
- `instanceof WeakMap` / `instanceof WeakSet` が成立する。

## 弱参照 (GC) の挙動

- キーは **GC ルートに含めない**。回収後にスロット再利用へ備え、
  `Vm::gc()` の sweep 後にデッドキー/デッドコレクションのエントリを破棄する。
- WeakMap の **value は強く保持する** (疑似 ephemeron)。キーが死んだ後も value が
  残る点は仕様 (ephemeron) と異なる。
- 列挙 API が無いため、キー回収は JS から直接観測できない (Rust 内部テストで検証)。

## 明示的な制限 (exact limits)

1. **列挙 API なし (仕様どおり)**: `size` / `forEach` / `keys` / `values` / `entries` /
   `Symbol.iterator` は未定義。`for...of` は不可。これは要求どおりの「no enumeration」。
2. **非 object キーは例外を投げず無視する**: `set/add` は何もせず collection を返し、
   `get` は `undefined`、`has` は `false`、`delete` は `false`。仕様の
   `WeakMap.set` は NonObject で collection を返す点は一致するが、strict モードの
   `get/has/delete` が仕様では TypeError になる点とは異なる (当 VM は lenient)。
3. **コンストラクタ引数の iterable は無視する**: `new WeakMap([[k, v]])` /
   `new WeakSet([k])` は初期化されない (`WeakMap(...)/WeakSet(...)` 呼出形も同じ)。
4. **`prototype` メソッドの同一性**: `wm.get === WeakMap.prototype.get` は false
   (メソッドは呼出ごとに collection へ束縛生成される)。prototype 自体にメソッドは置かない。
5. **`WeakMap.prototype.constructor` は未設定**: 未設定のため `Object` にフォールバックする。
6. **identity は heap idx**: GC でスロットが再利用されると、旧キーと新キーが
   同一 idx を共有し得る。sweep 後のデッドキー除去で緩和しているが、
   「生成世代」の追跡はしていないため、同一 sweep 周期内に再利用された場合は
   稀に誤一致し得る。
7. **key に Builtin/Method 値 (組込み関数) は使えない**: ヒープ確保値ではないため
   object キーとみなさない (User function `Value::Func` は使える)。
8. **値の weak 性なし**: 上記のとおり value は強参照。キーと値の双方を回収する
   完全な ephemeron GC ではない。
9. **Test262 の WeakMap/WeakSet 詳細 (subscript、 Iteration、brand check の厳密な
   TypeError 等) は未対応**。 focused test 8 件で基本 API をカバー。

## 検証

- 新規 focused test 8 件 (vm.rs 内 `weak*`): 全 green。
- `cargo test` 全体: 307 unit + 9/3/1/5/33/18/30/10 integration = 416 passed / 0 failed。
  (起点 408 passed から +8)。
- `CARGO_TARGET_DIR` は D: の空き枯渇回避のため
  `C:/Users/neko-/AppData/Local/Temp/opencode/starail-target-weak` を使用。
