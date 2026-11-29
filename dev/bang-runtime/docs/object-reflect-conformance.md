# Object / Reflect 記述子・列挙セマンティクス (object-reflect-conformance)

起点: `fix/function-hoisting` @ `392f7f30`。担当: [yanagi](agents/list/yanagi.md)(v1)。

## 今回の完成項目

- **RequireObjectCoercible / ToObject**: `Object.keys` / `values` / `entries` /
  `getOwnPropertyNames` / `getOwnPropertySymbols` / `Reflect.ownKeys` /
  `Object.getOwnPropertyDescriptor` / `Reflect.getOwnPropertyDescriptor` が
  `null` / `undefined` に対して JS の `TypeError` を投げる。
  プリミティブに対してはラッパ相当として扱い、`getOwnPropertySymbols` は空配列を返す。
- **[[IsExtensible]]**: Object 以外の値には常に `true` を返す
  (`Object.isExtensible(1) === true`)。内部の `raw_is_extensible` は変更せず、
  `[[DefineOwnProperty]]` の判定は従来どおり。
- **挿入順の追跡**: オブジェクトリテラル生成時に `Heap` の `order` を記録する。
  これにより `ownKeys` / `keys` / `values` / `entries` / `for-in` の文字列キー順が
  ソース順になる (従来は BTreeMap の辞書順に落ちていた)。
- **シンボルキーの順序**: `ownKeys` / `getOwnPropertySymbols` は id 順ではなく
  `order` に記録された挿入順で返す。
- **配列の穴**: `delete a[i]` で出来た `Value::Hole` は own property ではないため、
  `keys` / `values` / `entries` / `getOwnPropertyNames` / `Reflect.ownKeys` から除外する。
- **配列 length の定義**: `write_data_prop` が `Value::Arr` を扱い、
  `Object.defineProperty(a, 'length', ...)` と `Object.freeze/seal` による
  length の非 writable 化が効くようになった。
- **freeze/seal と Proxy**: `preventExtensions` trap が `false` を返した場合、
  `Object.freeze` / `Object.seal` は `TypeError` を投げる
  (`Reflect.preventExtensions` は `false` を返す traditional な経路を維持)。

## 既存の土台 (変更せず利用)

- ディスクリプタ 4 フラグの追跡と ValidateAndApplyPropertyDescriptor
  (`descriptor_flags.rs` / `descriptor_validation.rs`)
- `Object.freeze` / `seal` / `isFrozen` / `isSealed` の整合性判定
- `Object.values` / `entries` が `Object.keys` と同じキー列挙を共有し、
  getter と Proxy の `get` trap を起動する仕組み
- `globalThis` の束縛由来ディスクリプタと列挙 (書き込み時にヒープ field も作るため
  `getOwnPropertyNames` / `Reflect.ownKeys` にも現れる)
- Proxy の `ownKeys` / `getOwnPropertyDescriptor` / `defineProperty` / `deleteProperty`
  不変条件チェック

## 回帰テスト

`crates/starail-engine/tests/object_reflect_conformance.rs` に 20 件を追加。
`cargo test` は unit 381 + integration 全件 green (新規 20 件を含む)。

## 既知の制限

- 配列 `length` を `Object.defineProperty` で**縮小**する処理は未実装
  (内部表現を作り直す必要があるため、拡張のみ対応)。freeze/seal のフラグ更新には影響しない。
- `globalThis` の組み込み束縛 (`Object` など) は仕様上は own property だが、
  本エンジンでは `Object.hasOwn(globalThis, 'Object') === false` という既存挙動を維持した。
- Proxy の `getOwnPropertyDescriptor` trap が返す descriptor に `configurable` が無い場合の
  完全な正規化は未実装。
