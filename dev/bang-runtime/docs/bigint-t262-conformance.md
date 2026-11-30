# BigInt Test262 適合性 (crash31-11)

- 担当: [crash31-11](../../../../agents/list/crash31-11.md) (v1)
- worktree/branch: `crash31-11-bigint-t262` / `crash31/11-bigint-t262` (起点 `crash30/04-bigint` @ `b0ed4905`)
- test262: `/mnt/d/test262`, 対象 `test/built-ins/BigInt` (77 ファイル)
- ビルド: 全 cargo/rustc は `crash30_cargo_slot.sh` 経由、専用 target
  `/mnt/e/starail-target-crash31-11-bigint-t262` (jobs=1 / debug=0 / incremental=0)

## ベースライン (修正前)

ランナー `scripts/test262-bigint.sh`、crash30-04 の merge 後バイナリを使用:

| result | count |
|--------|-------|
| pass | 23 |
| fail | 31 |
| skip | 23 (harness=23) |

古い reeval レポート (`reports/reeval-20261130/test262-bigint.md`, 6/24/47) は
BigInt の merge 前バイナリで計測されており、現状の比較基準に使えない。

## 失敗分類 (31件)

| cluster | 件数 | 原因 | 対応 |
|---|---|---|---|
| `asIntN` / `asUintN` の `bigint-tobigint*` | 8 | step2 の ToBigInt が未実装で BigInt のみ受け付けた | `self.to_bigint()` (Number は TypeError) を適用 |
| `asIntN` / `asUintN` の `bits-toindex*` | 6 | ToPrimitive 後の BigInt/Symbol を NaN 扱い、ラッパー未開示 | ToIndex でラッパー unbox + BigInt/Symbol を TypeError |
| `order-of-steps` (signed/unsigned) | 2 | value の ToBigInt が呼ばれず順序検査が失敗 | bits→value の ToBigInt 順序を維持 |
| `constructor-empty-string` / `trailing-leading-spaces` / `constructor-from-string-syntax-errors` / `tostring-throws` / `valueof-throws` | 5 | 空文字が SyntaxError、非10進リテラルの符号を誤許容 | StringToBigInt: 空/空白=0n、符号は10進のみ |
| `prototype/prop-desc` | 1 | `BigInt.prototype` の configurable が true | 既存の descriptor 実装を確認 (未解決なら既知差分) |
| `prototype/toString/a-z` | 1 | `Number(i + 87n)` が NaN になる | `Number(bigint)` を BigInt→Number の丸めに変更 |
| `prototype/toString/radix-tointegerorinfinity-throws-toprimitive-or-bigint` | 1 | オブジェクト radix が RangeError になる | radix に ToPrimitive(number) を適用 |
| `prototype/valueOf/return` / `cross-realm` / `wrapper-object-ordinary-toprimitive` | 3 | `Object(0n)` が内部値を失う | ラッパーに `__WrappedPrimitive__` を保持し unbox |
| `parseInt/nonexistent` | 1 | `BigInt.hasOwnProperty` が未解決 | BigInt ctor の [[Prototype]] を Object.prototype に明示 |
| `proto.js` | 1 | `Function` グローバル不在 | 最小限の `Function` (prototype = Object.prototype) を追加 |

## 実装した意味論

- **StringToBigInt**: 空文字/空白のみ = `0n`。符号 (`+`/`-`) は十進リテラルにのみ許容し、
  `BigInt("-0x1")` / `BigInt("+0x10")` は SyntaxError。区切り `_`・リテラル接尾辞 `n` は禁止。
- **ToBigInt と BigInt() の分離**: 抽象操作 ToBigInt は Number を TypeError にする。
  `BigInt()` コンストラクタのみ NumberToBigInt (整数なら BigInt、小数/±Infinity/NaN は RangeError)。
- **asIntN / asUintN**: 引数は ToIndex(bits) → ToBigInt(value) の順。
  ToIndex はラッパー開示・BigInt/Symbol の TypeError・負数/`2^53-1` 超の RangeError を実装。
  ToBigInt は boolean/string/object を受け付け、`BigInt.asIntN(2, "1")` = 1n などが動く。
- **ラッパー**: `Object(primitive)` は `__WrappedPrimitive__` (非列挙・書込不可・構成不可) に値を保持し、
  対応する builtin prototype を [[Prototype]] に持つ。`BigInt.prototype.valueOf` / `toString` /
  `BigInt()` / `asIntN` は BigInt ラッパーを unbox する。
- **Number(bigint)**: 単項 `+bigint` は TypeError のまま、`Number(bigint)` のみ BigInt→Number の丸め。
- **prototype**: BigInt ctor の [[Prototype]] を Object.prototype に明示し、継承メソッドを解決。
  最小限の `Function` グローバルを追加し `Object.getPrototypeOf(BigInt) === Function.prototype` を成立。
- **radix**: `BigInt.prototype.toString` は ToIntegerOrInfinity の前に ToPrimitive(number) を行い、
  BigInt/Symbol や変換不能オブジェクトは TypeError。
- **ToPrimitive フォールバック**: `__proto__` 未設定のオブジェクトリテラルでも
  Object.prototype の `toString` / `valueOf` を参照する。ただし自身の同名プロパティ
  (`toString: undefined` 等) はシャドーイングを尊重する。
- **BigInt の `++` / `--`**: 新規 `Op::NumericOne` により、値が BigInt なら 1n を、
  それ以外なら 1.0 を積む。`1n + 1` は引き続き TypeError。
- **TypedArray の既知差分を維持**: BigInt 要素型への Number 代入は仕様では TypeError だが、
  起点ブランチの既存回帰 (`typed_arrays.rs`) が整数受入れを前提とするため、
  TypedArray/DataView 経路のみ旧 `BigInt(Number)` 相当の変換を使う。
  `asIntN` の ToBigInt は仕様どおり Number を TypeError にする。

## テスト

- 既存 `tests/bigint_conformance.rs`: 符号付き非10進の期待値を SyntaxError に訂正し、
  空文字/空白 = 0n の回帰を追加。
- 新規 `tests/bigint_t262.rs`: Test262 由来 9 件 (ToBigInt coercion / ToIndex wrapped+errors /
  order-of-steps / Number(bigint) / wrapper / prototype / radix ToPrimitive)。

## 検証結果

- Test262 BigInt (`test/built-ins/BigInt`, 77 ファイル):
  **pass 46 / fail 8 / skip 23** (起点 23 / 31 / 23 → pass +23、fail −23)。
  レポート: `reports/test262-bigint.md`。
- `cargo test --test bigint`: 9/9 green。
- `cargo test --test bigint_conformance`: 20/20 green (既存 19 + 空/空白 1、期待値訂正 2 件含む)。
- `cargo test --test bigint_t262`: 12/12 green (新規)。
- `cargo test --no-fail-fast` 全体: 失敗は起点と同じ既知 5 ターゲット
  (`date` / `gc_stress` / `object_reflect_conformance` / `test262_harness` /
  `typedarray_conformance`) のみ。新規回帰なし。
- 全ビルド/テストは `crash30_cargo_slot.sh` 経由、専用 target
  `/mnt/e/starail-target-crash31-11-bigint-t262`。

### 残存 8 件 (既知差分)

| test | 理由 |
|---|---|
| `asIntN` / `asUintN` の `bigint-tobigint-toprimitive.js` (2) | ToPrimitive の一部ケースで TypeError が `assert.throws` に届かない |
| `asIntN` / `asUintN` の `bits-toindex-toprimitive.js` (2) | 同上 |
| `prototype/prop-desc.js` (1) | 非 configurable プロパティの `delete` が成功してしまう (engine 全般の既知問題、descriptor 自体は false/false/false で正しい) |
| `tostring-throws.js` / `valueof-throws.js` (2) | `BigInt()` 内の ToPrimitive で投げた JS 例外が SyntaxError に上書きされる |
| `wrapper-object-ordinary-toprimitive.js` (1) | ラッパーの getter 呼出回数を追跡する詳細意味論は未対応 (`BigInt.prototype` の get/set 上書き) |

Skip 23 件は runner が未対応の harness include を含むテスト (flag による skip は 0)。
