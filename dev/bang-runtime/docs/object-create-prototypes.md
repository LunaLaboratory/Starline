# Object.create / per-instance [[Prototype]] 実装メモ

**担当**: [hoshikage](../../../../agents/list/hoshikage.md) (v1)
**ブランチ**: `object-create-prototypes` (起点 `2cdf30ab`)
**ビルド**: `CARGO_TARGET_DIR=E:/starail-cargo-targets/object-create-prototypes`,
`CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`

## 概要

ES2022 の `Object.create` と per-instance な `[[Prototype]]` 操作を実装した。

### 変更点

1. **`Builtin::ObjectCreate`** (`src/gc.rs`)
   - `Object.create(O, Properties)` を Rust 側 builtin として登録。
   - `O` が Object / Null 以外なら TypeError。
   - `Properties` が undefined 以外で Object でなければ TypeError。
   - `Properties` の own enumerable (string + symbol) キーを `DefinePropertyOrThrow` 相当で写す。
     `Desc = Get(Properties, K)` を ToPropertyDescriptor の入力に使う (列挙性判定は
     `GetOwnPropertyDescriptor(Properties, K)` の `enumerable` を使用)。

2. **per-instance [[Prototype]] テーブル** (`Vm::instance_protos`)
   - 従来の `__proto__` フィールドは `Value::Obj` 専用の互換表現として維持。
   - Obj / Arr / Func の全ヒープ種別を `HashMap<heap idx, Value>` で上書き可能にした。
   - 参照先 helpers: `declared_proto()` (明示設定のみ) / `raw_proto()` (既定値込み)。
   - property get (`get_member_recv`)、`in` (`has_property`)、代入時の継承 setter、
     `instanceof`、Symbol キー探索がこのテーブルを参照する。
   - GC 時は値を root し、回収されたキー (idx) を sweep 後に除去して idx 再利用による誤参照を防止。

3. **get / setPrototypeOf**
   - `set_prototype_of` に循環ガード (OrdinarySetPrototypeOf) を追加。
     `O` が `V` の連鎖に現れたら false (Object 側は TypeError、Reflect 側は false)。
   - 不正な proto (Object / null 以外) は `set_prototype_of` が単に false を返し、
     `Reflect.setPrototypeOf` は false、`Object.setPrototypeOf` は TypeError を投げる。
   - 非拡張オブジェクトへの設定は false のまま。
   - `Value::Func` の `__proto__` 読み取りも per-instance 値を優先。

4. **Proxy 連携**
   - `getPrototypeOf` / `setPrototypeOf` trap は既存経路を維持。
   - Proxy を `[[Prototype]]` に持つオブジェクトのプロパティ探索、
     Proxy を `Properties` に持つ `Object.create` も動作する。

## テスト

`tests/object_create_prototypes.rs` (17 tests):
- null proto、動的な proto 差し替え、インスタンス間の独立
- データ/アクセサ・Symbol ディスクリプタ、不正引数
- get/setPrototypeOf の返却契約、非拡張オブジェクト
- 配列・関数の per-instance proto、`instanceof`
- 直接/間接/多段の循環ガード
- Proxy trap 呼出・invariant 違反・Proxy proto/properties

## 既知の残件 (起点コミットから既存)

全テスト実行で 3 件の既存失敗あり (すべて `2cdf30ab` でも再現):
- `array_conformance::sort_is_stable_coerces_comparator_and_moves_missing_to_end`
- `intl_conformance::number_format_to_parts_and_resolved_options`
- `test262_harness::host_262_create_realm_exposes_intrinsics`

今回の変更で新たに壊れたテストはなし (unit 419 + 新規 17 ほか全 green)。
