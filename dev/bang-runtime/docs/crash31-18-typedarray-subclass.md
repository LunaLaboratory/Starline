# crash31-18: TypedArray.from/of subclass receiver + SAB grow view tracking

base: `fa1d97c3` (branch `crash31/18-typedarray-subclass`)

## 目的

crash30 計画の task 25 (typedarray-subclass) の残差を実装する。

1. `%TypedArray%.from` / `%TypedArray%.of` を subclass コンストラクタ
   (`class My extends Uint8Array {}` 等) に対して正しく動作させる。
2. growable `SharedArrayBuffer` の grow に合わせて length-tracking view の
   `length` / `byteLength` (および Atomics 用 `SharedView.elements`) を追従させる。
3. Float16 は対象外 (ES2025 の機能のため KPI から除外)。

## 実装

### TypedArray.from/of の receiver

- `gc.rs`: `TypedArrayFrom` / `TypedArrayOf` を `is_proto_method()` に追加。
  これらは `needs_receiver()` に含まれていたが `is_proto_method()` に無く、
  `Uint8Array.of(...)` が receiver 無しの `call_builtin` 経路へ流れて
  `typed_array_method` の実装に到達していなかった (undefined を返す原因)。
- `ta_kind_of_ctor_receiver`: 従来の `ta_ctors` 引き (`Value::Obj` のみ) を
  拡張し、クラスの静的継承を表す `func_super` と `[[Prototype]]` の両方を
  辿って builtin ctor の `TaKind` を解決する。
- `ta_create_from_ctor`: `TypedArrayCreate(C, « len »)` 相当。
  `sync_new_value(C, [len], C)` で実際に `new C(len)` を呼び、戻り値が
  同種別の TypedArray であることを検証する (独自 constructor / prototype を尊重)。
- `of` / `from` は同種別の配列を直接確保せず、上記で作った配列へ
  `set_member` で要素を書き込む。mapfn / thisArg / BigInt 変換は従来どおり。

### growable SAB の view tracking

- `ViewMeta` に `track_length: bool` を追加。
- growable SAB に **length 引数なし**で TypedArray を作った場合のみ
  `ta_mark_length_tracking` でフラグを立てる (明示 length の固定長 view は対象外)。
- `SharedArrayBuffer.prototype.grow` 後に `ta_sync_grow_views` を呼び、
  対象 view の `length` を `(newByteLength - byteOffset) / elementSize` へ更新。
  `length` / `byteLength` getter は `ViewMeta.length` を参照するため自動的に反映される。
  Atomics が使う `SharedView.elements` も同時に更新する。
- `grow` の戻り値 (既存実装は newLength を返す) は今回の範囲では変更しない
  (既存 unit test `growable_shared_array_buffer` が期待値に依存するため)。

## 回帰テスト

`tests/typedarray_subclass_residual.rs` に 8 test を追加:

- subclass `of` / `from` (mapfn 付き) の prototype / instanceof / 値
- subclass の独自 constructor が呼ばれること (`tag` フィールド)
- builtin receiver と不正 receiver の従来どおりの動作
- growable SAB の tracking view (grow 前後、書き込み、2 回目の grow)
- 明示 length の固定 view は追従しないこと
- byteOffset / 要素サイズを考慮した追従 (`Uint16Array(sab, 2)`)
- 非 growable SAB は追従しないこと

## ビルド / 実行

`crash30_cargo_slot.sh` 経由、専用 target:

```bash
CARGO_TARGET_DIR=/mnt/e/starail-target-crash31-18-typedarray-subclass \
  bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh \
  cargo test -j 1 --test typedarray_subclass_residual
```
