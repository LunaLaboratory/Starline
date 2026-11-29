# ES module namespace conformance (tsukimori, branch `modules-namespace-conformance`, base `integration-round2` @ `a3720572`)

既存の module conformance (`kagura` / `nagisa` / `hoshino` / `hayate`) を拡張し、
namespace exotic object と `export *` の評価完了処理における 2 つの不具合を修正した。

## 修正 (crates/starail-engine/src/vm.rs)

1. **`export *` の確定を namespace 更新より先に行う** (`eval_module_inner`)
   - 循環 import 中に作られた namespace は、モジュール評価完了時に
     `refresh_namespace` で export 表を反映される。従来は `refresh_namespace` の
     **後**に `finalize_star_exports` を呼んでいたため、`export *` で追加された
     名前が namespace のキー/アクセサに現れなかった。
   - `finalize_star_exports(name)` → `refresh_namespace(name)` の順に変更。
   - 回帰テスト: `cyclic_self_namespace_sees_star_exports_after_evaluation`
     (自己 import で評価中に掴んだ namespace が `starred` を含むか)。

2. **namespace の `@@toStringTag` を spec 通りのディスクリプタにする** (`namespace_object`)
   - `Symbol.toStringTag` は値 `"Module"` のデータプロパティだが、
     既定フラグ (writable/enumerable/configurable = true) のままだった。
   - `set_prop_flags(..., DataFlags { writable: false, enumerable: false,
     configurable: false })` を設定。`Object.prototype.toString.call(ns)`
     は従来どおり `"[object Module]"`。

## テスト

`crates/starail-engine/tests/modules_namespace_conformance.rs` を新規追加 (14 件):

- namespace exotic: `@@toStringTag` ディスクリプタ / `Object.freeze`・`seal`・
  `preventExtensions` が TypeError / `in`・`Reflect.has`・`hasOwnProperty` /
  `for...in` のソート列挙。
- `export *`: 循環 + star の解決 (`cyclic_self_namespace_sees_star_exports_after_evaluation`)、
  2 ホップの live binding、`export { x } from` による曖昧名の上書き、
  `default` を転送しないこと。
- default: `export { v as default }` の live binding、combined import
  (`import d, { x }` / `import d, * as ns`)。
- cyclic TDZ: 循環中に確保した import 束縛が解決後 live であること。
- TLA / Promise: `await import()` を含む TLA module、複数 `await` の順序。

## 検証

低メモリ設定 (`CARGO_BUILD_JOBS=1` / `CARGO_PROFILE_DEV_DEBUG=0` /
`CARGO_INCREMENTAL=0` / `cargo -j 1`) で実施:

- 新規テスト 14/14 green。
- lib unit 424/424 green、modules / dynamic_import / promise 群 green。
- 以下の失敗は **起点コミット側の既存失敗** であり、本変更とは無関係
  (vm.rs を HEAD に戻した状態でも同一): `date` 8 件 (TZ 依存)、
  `gc_stress` 1、`object_reflect_conformance` 1、`test262_harness` 2、
  `typedarray_conformance` 1。
