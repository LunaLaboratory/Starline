# builtin prototype exposure

## 問題

`install_builtins()` は `Object.prototype` / `Array.prototype` / `String.prototype` を
空オブジェクトとして作り、実際のメソッドは `get_member_recv` がreceiver型に応じて
`Value::Method(b, recv)` として返していた。そのため:

- `Array.prototype.map` / `Object.prototype.hasOwnProperty` が `undefined` になり、
  Test262 で `TypeError: undefined is not a function` を量産した。
- `Promise.prototype` がコンストラクタへ結び付いていなかった。
- プロトタイプから取り出した `Value::Builtin` に `.call` すると
  `プロパティアクセス不可: Builtin(...)` 例外になった。

## 修正

1. `gc.rs` に `Builtin::is_proto_method()` を追加。receiver を必要とする
   Array/String/RegExp/Promise/Error/Object/Map/Set/Intl 等のメソッドを列挙する。
   `operation()` の `_ => "Promise"` を末尾へ移し、`then/catch/finally` と new
   Object 基本メソッドの名前を追加した (名称が "Promise" 化する不具合も解消)。
2. `install_builtins()` / `install_primitive_ctors()` で各 prototype に
   `Value::Builtin` を列挙不可データプロパティとして公開
   (`expose_proto_methods`)。`constructor` 逆参照、`[Symbol.toStringTag]`、
   `Ctor.prototype` の {W:false,E:false,C:false} も揃えた。
3. `get_member_recv` に `Value::Builtin` のプロパティアクセス分岐を追加し、
   `call` / `apply` / `bind` / `name` を提供 (未知名は例外でなく `undefined`)。
4. `CallMethod` / `CallMethodArray` / `do_call` / `do_call_with_this` /
   `sync_call_value` を `is_proto_method()` で判定し、
   `Array.prototype.map.call(arr, f)` や `Reflect.apply(...)` を
   `invoke_method(b, this, args)` へ接続した。
5. `Object.prototype.hasOwnProperty/isPrototypeOf/propertyIsEnumerable/
   toString/valueOf/toLocaleString` と `Array/String.prototype.toString` 等を
   新規 Builtin として実装。`[object Tag]` は `@@toStringTag` を優先する。

## 副次的な修正 (既存バグの顕在化)

prototypes の確保で GC タイミングが前倒しになり、side table にしか無い
`reg_exp_indices_groups` / `template_raw` が回収されて
`オブジェクトでない値` になる既存バグが顕在化した。`gc()` の roots に両表を追加。

## 検証

- `cargo test -j 1` (低メモリ設定): 401 unit + 全 integration green
  (新規 `tests/builtin_prototype_exposure.rs` 10 tests)。
- Test262 (WSL、`/mnt/d/test262`、低メモリビルド):
  Object 480→594 pass、String 326→447、RegExp 421→437、Promise 14→30、
  Reflect 16→16 (差分は `reports/kirin/` を参照)。
