# TypedArray / DataView 残り準拠 (yukina)

- branch: `typedarray-remaining-conformance`
- 起点: `integration-round2` @ `a3720572`
- worktree: `E:/starail/worktrees/typedarray-remaining-conformance`
- 実装: `dev/bang-runtime/crates/starail-engine/src/{gc.rs,vm.rs}`
- テスト: `dev/bang-runtime/crates/starail-engine/tests/typedarray_remaining.rs` (9 tests)

## 実装内容

### 1. prototype accessor descriptor
- 新 Builtin `TaViewGetter(u8)` を追加し、以下を prototype の非列挙 accessor として公開:
  - `ArrayBuffer.prototype`: `byteLength` / `resizable` / `maxByteLength` / `detached`
  - `TypedArray.prototype`: `buffer` / `byteOffset` / `byteLength` / `length`
  - `DataView.prototype`: `buffer` / `byteOffset` / `byteLength`
- `BYTES_PER_ELEMENT` を prototype / constructor の両方で
  `{writable:false, enumerable:false, configurable:false}` に設定。
- 各 prototype に `constructor` を非列挙・書込可・構成可で設定。
- TypedArray / DataView / ArrayBuffer のメソッドを `is_proto_method()` に登録し、
  プロトタイプから取り出した関数を `.call()` できるようにした。

### 2. integer-indexed exotic properties
- 添字要素の `[[GetOwnProperty]]` を `writable:true, enumerable:true, configurable:true` に修正。
- `[[Delete]]` は正規整数添字を削除せず `true` を返す。
- `in` 演算子が View の仮想 own プロパティを参照するようにし、範囲外添字は `false`。

### 3. detached / resizable buffer
- detach 済み buffer に対して `ArrayBuffer.prototype.slice` /
  `DataView()` / `TypedArray()` が `TypeError` を投げるようにした。
- `ArrayBuffer.prototype.resizable` / `maxByteLength` getter は detach 済みなら `TypeError`。
- `ViewMeta.track_len` を追加。`new K(buffer)` のように length を省略した
  resizable buffer 上の View は `resize()` に長さが追従する。
  固定長 View は範囲外になった時点で長さ 0 になる (ES2023+ の挙動)。

### 4. species
- `ta_species_create` / `ab_species_create` を追加。
  `slice` / `subarray` / `map` / `filter` / `ArrayBuffer.prototype.slice` が
  `constructor[Symbol.species]` を使って結果を生成する。
- `class X extends Uint8Array {}` の静的継承 (`func_super`) を Symbol ルックアップでも
  辿るようにし、`X[Symbol.species] === X` と `instanceof X` を成立させた。
- species ctor が作った View の `[[Prototype]]` を ctor.prototype に揃える。

### 5. 要素変換 / DataView オフセット
- 既存の ToUintN / ToUint8Clamp / BigInt 変換を回帰テストで固定。
- DataView の byteOffset/byteLength、エンディアン、境界チェック、
  detach 済み buffer へのアクセスを回帰テストで固定。

## 検証

- `cargo test -j 1 --test typedarray_remaining`: 9 / 9 green。
- `cargo test -j 1 --no-fail-fast` (低メモリ設定):
  - lib 424 green、`typed_array_methods` 5 green、`typed_arrays` 12 green、
    `typedarray_conformance` 11 green、`typedarray_remaining` 9 green。
  - 既知の事前失敗 (基点コミットでも同じ): `date` 8、`gc_stress` 1、
    `object_reflect_conformance` 1、`test262_harness` 2。
- ビルド設定: `CARGO_BUILD_JOBS=1` / `CARGO_PROFILE_DEV_DEBUG=0` /
  `CARGO_INCREMENTAL=0` / `cargo -j 1`。

## 未対応 (今後の課題)

- `ArrayBuffer.prototype.slice` の species が非 ArrayBuffer を返した場合の
  厳密な TypeError 判定は寛容 (オブジェクトをそのまま返す)。
- `SharedArrayBuffer.prototype.grow()` 時の View 追従は未実装。
- `Float16Array` / `getFloat16` / `setFloat16` は ES2025 のため対象外。
- `TypedArray.from` / `of` は subclass receiver (`Value::Func`) を未対応。
- class prototype の `constructor` 自動定義はエンジン側の共通課題 (テストでは明示)。
