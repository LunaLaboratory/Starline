# Object ES2022 残セマンティクス適合 (object-remaining-conformance)

作業者: [tsukihana](../../../agents/list/tsukihana.md)(v1) (当初 `shinonome` を名乗ったが既存 Supervisor と重複のため改名)
起点: `integration-round2` @ `a3720572` (Object.create / per-instance prototype は統合済み)

## 範囲と ES2022 判定

| API | ES バージョン | 対応 |
|---|---|---|
| `Object.getOwnPropertyDescriptors` | ES2017 (ES2022 に含まれる) | 実装 |
| `Object.fromEntries` | ES2019 (ES2022 に含まれる) | 実装 |
| `Object.groupBy` | **ES2024** | ES2022 外のためスキップ |
| `Array.prototype.toSorted` | **ES2023** | ES2022 外のためスキップ |
| `Object(value)` / `new Object(value)` の型強制 | ES5 以降 | ToObject ラッパを実装 |
| prototype / property descriptor edge | ES2022 | 実装 |
| Proxy ownKeys / descriptor 不変条件 | ES2015 以降 | Object 側の呼出経路を補完 |

## 実装内容

### `Object.getOwnPropertyDescriptors(O)`

- `Builtin::ObjectGetOwnPropertyDescriptors` を追加し、`Object` 静的メソッドとして登録。
- 非 Object は TypeError (仕様どおり ToObject しない)。
- `own_keys` (Proxy の `ownKeys` trap を含む) で全キー (文字列 + Symbol、非列挙含む) を列挙し、
  `get_own_property_descriptor` で完全なディスクリプタを取得、`create_data_property` で結果へ定義。
- getter は起動せず、`value` の取得だけ行う。

### `Object.fromEntries(iterable)`

- `Builtin::ObjectFromEntries` を追加。
- `materialize_iterable` で配列 / Map / 文字列 / 一般 iterable を駆動。
- entry が Object でなければ TypeError。key は `to_property_key`、value は `Get(entry, "1")`。
- プロパティ定義は `CreateDataProperty` 相当 (writable / enumerable / configurable = true)。
  このため `__proto__` キーが元オブジェクトの [[Prototype]] を汚さない。

### Object コンストラクタの型強制

- `Builtin::ObjectCtor` を拡張。undefined / null は新規通常オブジェクト、Object はそのまま、
  プリミティブは `to_object_wrapper` でラッパへ変換。
- ラッパ内部値は side table `wrapper_primitives` (heap idx -> primitive) に保持し、
  通常プロパティとして露出させない (GC の root / 回収も既存 side table と同様に処理)。
- 各ラッパは `Number` / `String` / `Boolean` / `Symbol` / `BigInt` prototype を per-instance
  [[Prototype]] として持つ。String ラッパは index / length own property を持つ。
- `valueOf` / `toString` / ToPrimitive / ToNumber / 二項演算が内部値を参照するため、
  `Object(3) + 2 === 5`、`String(Object('ab')) === 'ab'` が成立。
- `Object.prototype.toString.call(Object(3)) === "[object Number]"` となるよう
  `builtin_to_string_tag` が prototype 連鎖の @@toStringTag を辿るようにした。

### prototype / descriptor edge cases

- `Object.defineProperties` は `OwnPropertyKeys` (Symbol + 非列挙) を使い、
  全ディスクリプタを先に収集してから定義する。`Properties` が undefined/null は TypeError。
- `ToPropertyDescriptor` の入力不正 (非 Object)、データ/アクセサ同時指定、
  非 callable の get/set を TypeError に統一 (Object / Reflect 共通)。
- `Object.getOwnPropertyDescriptor` は ToObject、Reflect 版は非 Object を TypeError に分離。
  String プリミティブの index / length ディスクリプタが取得できる。
- `Object.getPrototypeOf` は ToObject、Reflect 版は TypeError に分離。
- `Object.isExtensible` は非 Object に false、Reflect 版は TypeError。
  `Object.preventExtensions` は非 Object をそのまま返し、Reflect 版は TypeError。
- `Object` の静的メソッドすべてを非列挙に変更。
- 通常のデータプロパティ `"__proto__"` が [[Prototype]] として誤認されないよう
  `declared_proto` が Object/null 以外の値を無視するようにした。

### Proxy ownKeys / descriptor 不変条件

- `getOwnPropertyDescriptor` trap 結果を CompletePropertyDescriptor で正規化し、
  省略フィールドを false / undefined で埋めて FromPropertyDescriptor 相当の完全な形で返す。
- 新規または configurable な target プロパティを非 configurable と報告する不変条件を追加。
- `Object.getOwnPropertyDescriptors` / `Object.keys` などが同じ不変条件チェックを経由するため、
  Object 静的メソッド側からも違反が TypeError になる。

## テスト

`tests/object_es2022_conformance.rs` (19 tests、すべて green) を追加。
既存テストのうち ES2022 と不一致だった 3 箇所の期待値を仕様どおりに修正:

- `descriptor_validation`: データ/アクセサ併用は `false` ではなく `TypeError`。
- `object_reflect_conformance`: `Object.isExtensible(1)` は `true` ではなく `false` (2 箇所)。

## 検証 (低メモリ設定: CARGO_BUILD_JOBS=1 / CARGO_PROFILE_DEV_DEBUG=0 /
CARGO_INCREMENTAL=0 / cargo -j 1)

- 新規テスト: 19 passed / 0 failed。
- 全テスト: 追加後もベースラインと同一の失敗のみ。
  - 事前存在: `date` 8 件、`gc_stress` 1 件、`test262_harness` 2 件、
    `typedarray_conformance` 1 件 (すべて起点 a3720572 でも失敗)。
  - 事前存在だった `object_reflect_conformance::proxy_own_keys_trap_drives_keys_values_entries_and_forin`
    は本変更で解消 (descriptor 完全化による)。
- 新規回帰はなし。
