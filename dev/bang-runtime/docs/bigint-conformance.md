# BigInt ES2022 適合性 (bigint-conformance)

- 担当: [kuzunoha](../../../../agents/list/kuzunoha.md) (v1)
- 起点: `integration-round2` @ `a3720572`
- branch/worktree: `bigint-conformance` / `E:/starail/worktrees/bigint-conformance`

## 実装した意味論

### リテラル・型変換
- 十進/0x/0b/0o リテラルは従来どおり。数値区切り `1_000n` も oxc が除去するためそのまま動作。
- `StringToBigInt` を厳格化。`num_bigint::parse_bytes` は `_` を無視し `+`/`-` を再解釈するため、
  桁文字の明示検証を追加。`BigInt("1_0")`, `BigInt("++1")`, `BigInt("")` は SyntaxError。
- `ToBigInt` でオブジェクトを `ToPrimitive(number)` へ開示。`BigInt({valueOf(){return 7n}})` = 7n、
  `BigInt([1])` = 1n。Number は整数のみ (小数/±Infinity/NaN は RangeError)。
- `bigint_from_f64` は -0 を 0n に、2^53 を超える整数も正確に変換。

### 算術・除算・剰余
- `num_bigint` の `/` は 0 方向切捨て、`%` は被除数符号を保持 (ES2022 BigInt と一致)。
- 0 での除算/剰余は RangeError。BigInt と Number の混合は TypeError。

### べき乗 (`**` / `**=`)
- AST に `BinOp::Pow` を追加。oxc の `Exponential` を変換し、compiler は `Op::Bin` 経由で
  `apply_bin` へ渡す。
- BigInt は 2 乗法 (`bigint_pow`) で計算。負の指数は RangeError (`2n ** -1n`)、
  混合型は TypeError。Number は `powf`。

### 比較
- 関係演算 (`<`, `<=`, `>`, `>=`) で BigInt と Number を数学的な値として正確に比較
  (以前は TypeError)。`bigint_cmp_number` は有限整数は BigInt 化して比較し、
  非整数は `floor` との比較で正確に判定。NaN は順序なし、±Infinity も正しく扱う。
- 緩い等価 `1n == 1` は true (f64 丸めによる精度落ちを排除)。

### asIntN / asUintN
- `ToIndex` に準拠: NaN/undefined などは 0、`-0.9` は 0 に切捨て、負 (例 `-1`)・
  `2^53-1` 超・±Infinity は RangeError、BigInt/Symbol の bits は TypeError。
- 引数評価順は bits → value を維持。
- `bits > big.bits()` で非負の値は剰余/符号拡張なしに `big` を返すショートカットを設け、
  `2^53-1` のような巨大 bits でもメモリを確保せず正しい値を返す。

### TypedArray / DataView 連携
- `BigInt64Array` / `BigUint64Array` の読み書き・fill・map・includes、
  `DataView.getBigInt64/setBigInt64/getBigUint64/setBigUint64` を回帰テストで確認。

### prototype / descriptor 公開
- `BigInt.prototype.toString([radix])` / `valueOf()` / `toLocaleString()` を
  `Builtin` として追加し、`Value::BigInt` プリミティブからのプロパティアクセスで
  `Value::Method` を返すようにした。Function.prototype 由来の call/apply/bind も提供。
- radix は ToIntegerOrInfinity 準拠 (2..36、未指定/undefined は 10、範囲外は RangeError、
  BigInt/Symbol は TypeError)。負数は `-` を付けて絶対値を `to_str_radix`。
- `expose_proto_methods` により writable=true / enumerable=false / configurable=true。

## テスト

`tests/bigint_conformance.rs` に 19 件を追加 (全件 green)。

## 検証

- `cargo test --test bigint_conformance -j 1`: 19 passed。
- `cargo test -j 1 --no-fail-fast`: 新規テストと既存 424 unit + 各 integration は green。
  `date` / `gc_stress` / `object_reflect_conformance` / `test262_harness` /
  `typedarray_conformance` の 5 ターゲットは起点コミット `a3720572` でも同一に失敗
  (独立の detached worktree で確認)。今回の変更による回帰なし。

## 既知の差分

- TypedArray の BigInt 要素型への Number 代入は、仕様の `ToBigInt` なら TypeError だが
  本実装では `BigInt(Number)` と同じく整数なら受け付ける (既存挙動を維持)。
- `Function` グローバル自体は未導入のため `test/built-ins/BigInt/proto.js` は対象外。
