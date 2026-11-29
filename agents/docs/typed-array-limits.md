# TypedArray / ArrayBuffer / DataView 実装範囲 (typed-arrays branch)

- branch: `typed-arrays` (起点 `fix/function-hoisting` @ 18ce317d)
- 実装ファイル: `dev/bang-runtime/crates/starail-engine/src/{gc.rs,vm.rs}`
- テスト: `dev/bang-runtime/crates/starail-engine/tests/typed_arrays.rs` (7 tests)

## 実装済み

| 項目 | 内容 |
| --- | --- |
| ArrayBuffer | `new ArrayBuffer(n)` / `ArrayBuffer(n)`, `byteLength`, `slice(start,end)` (コピー), `ArrayBuffer.isView(x)`, `instanceof ArrayBuffer` |
| DataView | `new DataView(buffer[, byteOffset[, byteLength]])`, `buffer` / `byteOffset` / `byteLength`, 全 8 型の `getInt8/getUint8/getInt16/getUint16/getInt32/getUint32/getFloat32/getFloat64` と対応 `setXxx`。`littleEndian` 省略時は **false (ビッグエンディアン)** |
| TypedArray | `Int8/Uint8/Int16/Uint16/Int32/Uint32/Float32/Float64Array` (要件の Uint8 / Int32 / Float64 を含む)。`length`, `byteLength`, `byteOffset`, `buffer`, `BYTES_PER_ELEMENT`, `instanceof` |
| 添字 | 正規整数キーのみ (`"0"`, `"1"`, ...)。範囲外 read = `undefined`、範囲外 write = 無視 (仕様どおり) |
| メソッド | `get(index)`, `set(index,value)` / `set(arrayLike[,offset])` (両対応), `fill(value,start,end)`, `subarray(start,end)` (ストレージ共有), `at(index)` (負数対応) |
| 入力 | `new K(n)`, `new K(buffer, byteOffset, length)`, `new K(arrayLike)` / `new K(otherTypedArray)` (双方 `length` + 整数添字で読み取り) |
| 反復 | `for (const x of ta)` とスプレッド `[...ta]` は要素列を返す |
| エラー | 不正 length / 範囲外 DataView / 未整列 byteOffset は catch 可能な `RangeError`、`TypeError` |
| GC | バイト列とビュー情報を side table で管理。GC 時に buffer をルートとしてマークし、dead idx のエントリを削除 |

## 正確な制限 (未実装・近似)

1. **要素型**: 上記 8 種のみ。`Uint8ClampedArray`, `BigInt64Array`, `BigUint64Array` は未実装。
2. **SharedArrayBuffer / Atomics / transfer / detach / resize / maxByteLength** は未実装。
3. **TypedArray のバイトオーダ**: リトルエンディアン固定 (native LE 前提)。ビッグエンディアン実機には未対応。DataView は `littleEndian` 引数で BE/LE を明示的に切替可能。
4. **整数変換の近似**: `ToUintN` を `x.trunc() % 2^N` で実装。|x| > 2^53 では f64 の精度により仕様と異なる丸めになる場合がある。NaN / ±Infinity は 0 として扱う (仕様どおり)。Float32 は `f64 -> f32 -> f64` で丸める。
5. **確保上限**: 1 ArrayBuffer あたり **64 MiB**。これを超える length は `RangeError` (OOM 防御のための実装独自上限)。
6. **仮想プロパティ**: `byteLength`, `length`, `byteOffset`, `buffer`, `BYTES_PER_ELEMENT` は特殊処理の仮想プロパティであり、実際の accessor descriptor ではない。`Object.getOwnPropertyDescriptor(ta, "length")` 等には見えない。代入は strict モードでも **黙って無視** (仕様では TypeError)。
7. **プロトタイプ上のメソッド**: `ArrayBuffer.prototype.slice` / `DataView.prototype.getInt8` / `TypedArray.prototype.get` 等は `undefined`。メソッドはインスタンスへのアクセス時に `Value::Method` として生成されるため、プロトタイプ経由の `.call()` 等は使えない。
8. **Symbol.iterator**: 未実装 (`ta[Symbol.iterator] === undefined`)。ただし `for...of` とスプレッドはエンジンの添字反復経路で動作する。
9. **未実装メソッド**: `map/filter/reduce/forEach/sort/reverse/copyWithin/includes/indexOf/find/slice/join/toLocaleString/keys/values/entries` 等、`set()` の iterator 入力、`Symbol.species` による `slice/subarray` のサブクラス生成。
10. **arrayLike 入力**: `length` プロパティと整数添字を持つオブジェクトのみ対応。`length` のない iterable (Generator / Set / Map 等) は要素 0 として扱われる。
11. **文字列キー**: `"01"`, `"-0"`, `"1.0"` は正規整数添字ではないため通常のオブジェクトフィールドとして扱われ、要素にはならない。
12. **整列チェック**: TypedArray を buffer 上に作る場合のみ `byteOffset % BYTES_PER_ELEMENT === 0` を要求 (RangeError)。DataView には整列要件はない (仕様どおり)。
13. **型付き配列の `constructor`**: 各 prototype の `constructor` プロパティは未設定。`instanceof` はグローバル ctor の `prototype` フィールドで解決する。

## 追加実装 (typedarray-kinds branch, 上記制限 1 の解消)

- [asagi](agents/list/asagi.md) が 3 種を追加: `Uint8ClampedArray` (code 8), `BigInt64Array` (code 9), `BigUint64Array` (code 10)。グローバル ctor / prototype / `instanceof` / `BYTES_PER_ELEMENT` / 添字・`get`/`set`/`fill`/`subarray`/`at`/`for...of`/spread は既存 8 種と同じ経路で動作。
- **ToUint8Clamp**: NaN/負 -> 0、255 以上 -> 255、`.5` は偶数側へ丸める (ties-to-even: 0.5->0, 1.5->2, 2.5->2, 254.5->254)。
- **ToBigInt64 / ToBigUint64**: `ToBigInt` 後 2^64 で割った非負剰余をビット列として保持。読み出しは `Value::BigInt` を返すため `typeof` は `"bigint"`。Number の整数値も `ToBigInt` で BigInt 化され、非整数は RangeError。DataView の既存 8 型アクセッサには影響なし (メソッドコードは 0..7 のまま)。
- 64 MiB 上限・LE 固定・仮想プロパティ・プロトタイプ上のメソッド未設定等の他の制限は変更なし。DataView の `getBigInt64` / `setBigInt64` / `getBigUint64` / `setBigUint64` は未実装のまま。
- 回帰: `tests/typed_arrays.rs` 7 -> 12 tests、cargo test 484 passed / 0 failed。

## 追加実装 (typedarray-remaining-conformance branch, yukina)

- [yukina](agents/list/yukina.md)(v1) が上記制限 6/9 の一部を解消。
  `integration-round2` @ `a3720572` 起点。詳細は
  `dev/bang-runtime/docs/typedarray-remaining-conformance.md`。
- prototype に accessor descriptor (`buffer` / `byteOffset` / `byteLength` / `length` /
  `resizable` / `maxByteLength` / `detached`) を設置。`BYTES_PER_ELEMENT` と
  `constructor` のフラグも仕様どおり。
- integer-index exotic の descriptor を writable=true に修正し、[[Delete]] を
  「削除せず true」に、`in` を範囲外添字 false に修正。
- detach 済み buffer からの View 生成・slice を TypeError に。resizable buffer の
  length 省略 View は resize に追従、固定長 View は範囲外で長さ 0。
- `slice` / `subarray` / `map` / `filter` / `ArrayBuffer.slice` が species を使用。
- 残課題: SAB grow 追従、Float16、TypedArray.from/of の subclass receiver、
  class prototype の constructor 自動定義 (エンジン共通)。
