# crash30-16: String UTF-16 / builtin name-length residual

- base: `f986fe23` (`crash30/16-string-utf16`)
- scope: String UTF-16 code-unit coercion, `codePointAt` position coercion,
  lone-surrogate paths, builtin `name` / `length` descriptors.
- out of scope: ES2024 `isWellFormed` / `toWellFormed` (明示的に除外)。

## Engine changes

### `crates/starail-engine/src/gc.rs`

- `Builtin::arity()` を追加。String 系 (ctor / static / prototype) を中心に
  ES2022 の `length` 値を返す。未列挙の builtin は従来どおり 0。

### `crates/starail-engine/src/vm.rs`

- `string_recv_units()`: String.prototype 系の receiver を
  RequireObjectCoercible + ToString で UTF-16 コードユニット列に変換。
  null/undefined と Symbol は TypeError。オブジェクトは `to_primitive(..., "string")`
  を通すため独自 `toString` を尊重する。
- `js_to_number()` / `to_integer_or_infinity_arg()`: 引数の ToNumber で
  Symbol / BigInt を TypeError にし、オブジェクトは ToPrimitive(number) を通す。
  ToIntegerOrInfinity は `ta_to_int` で NaN→0、±∞ は saturate。
- `StrCharAt` / `StrCharCodeAt` / `StrCodePointAt` が上記 helpler を使うように変更。
  `codePointAt` は上位サロゲート + 下位サロゲートのみ結合し、
  孤立サロゲート (高位・下位とも) はコードユニット値を返す従来の正しい経路を維持。
- `String.fromCharCode` / `String.fromCodePoint` の引数も `js_to_number()` 経由に変更。
- `builtin_own_data()` が `Value::Builtin` / `Value::Method` の `name` / `length`
  を {writable:false, enumerable:false, configurable:true} の own data property として公開。
- `get_member()` の `Value::Builtin` 分岐を `Value::Method` にも拡張し、
  `length` を `Builtin::arity()` から返す (従来は常に 0 で property access も不可だった)。
- `raw_own_keys()` が組込み関数値の own keys として `length`, `name` を返す。

## Tests

`crates/starail-engine/tests/string_utf16_residual.rs` (8 tests):

- `codePointAt` 位置の ToIntegerOrInfinity (`''`, `'0'`, NaN, false, null, undefined,
  `[]`, `'1'`, true, `[1]`, 小数, 負, ±∞, オブジェクトの valueOf/toString)。
- 孤立サロゲート / サロゲートペアの各経路。
- receiver の ToString _coercion_ と null/undefined/Symbol の TypeError。
- `fromCodePoint` / `fromCharCode` の型変換と孤立サロゲート保持、範囲外 RangeError。
- builtin `name` / `length` の値とディスクリプタ (束縛メソッドを含む)。

## Verification

- cargo は全て WSL の
  `bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh`
  経由で実行 (CARGO_TARGET_DIR=/mnt/e/starail-target-crash30-16-string-utf16)。
- 結果は `agents/docs/cmdlog.md` と `CHANGELOG.md` に記録する。
