# Test262 harness compatibility coverage

- date: 2026/11/30
- engine: `starail-engine` (`run_file --test262`)
- base: `fix/function-hoisting` @ `7cc1de63`
- branch: `test262-harness-compat`

## 方針

上流の harness ファイルをそのまま評価せず、`run_source_test262()` が frontmatter の
`includes:` を見て生成プリュード (`src/test262_harness.rs`) を前置する。
通常の `starail run` には一切入らない (Test262 専用)。ランタイム意味論は変更していない。

## 対応範囲

| 項目 | 実装 | 備考 |
|------|------|------|
| `assert.js` 基本 | Rust 組込み + 生成プリュード | `assert` / `sameValue` / `strictEqual` / `notSameValue` |
| `assert.throws` | 生成プリュード (JS try/catch) | 例外の `name` で比較。`Test262Error` は文字列表現も受理 |
| `compareArray` / `assert.compareArray` | 生成プリュード + Rust 補助 | 配列だけでなく array-like (`length` + 整数添字) も許可。SameValue 比較 |
| `sta.js` | Rust 組込み | `Test262Error` (呼出に desugar) |
| `propertyHelper.js` | 生成プリュード | `verifyProperty` / `verifyCallableProperty` / `verifyAccessorProperty` と旧 API 一式。descriptor プリミティブのみ使用 |
| `detachArrayBuffer.js` | 生成プリュード + `$262` 組込み | 名称のみ。detach 印を付けるが `byteLength` / `slice` は未反映 |
| `$262.global` | Rust 組込み | `globalThis` |
| `$262.createRealm()` | Rust 組込み | 浅い realm: intrinsic への参照を集めた `global` を返す |
| `$262.evalScript()` | Rust 組込み | `eval` と同じく完了値を返す |
| `$262.detachArrayBuffer()` | Rust 組込み | 上記の通り限定対応 |

未知の include (例: `asyncHelpers.js`, `promiseHelper.js`, `isConstructor.js`) は
ランナー側で従来どおり skip する。

## ランナーの変更

`scripts/test262-common.sh`:

- `assert.throws` 使用を skip しない。
- 対応 include を持つテストを skip しない (未知 include は skip)。
- レポートの policy 行を生成プリュード前提に更新。

## テスト

- 単体: `cargo test --lib test262_harness` — 6 passed (frontmatter 解析、プリュード選択、
  strict ディレクティブ保持、include 一覧)。
- ランナー: `cargo test --test test262_harness` — 11 passed
  (`run_source_test262` 経由で `$262` / `assert.throws` / `compareArray` /
  property helper / strict を検証)。
- ローカル JS: `tests/local/test262_harness.js` を
  `run_file --test262 tests/local/test262_harness.js` で実行可能。

## 実測 (参考)

`TEST262_DIR=/home/nekomakura/test262`、1 ファイル 10 秒、先頭 N 件を抽出:

| 区分 | pass | fail | 備考 |
|------|------|------|------|
| `propertyHelper.js` (Object/defineProperty 先頭 30) | 16 | 14 | 旧 runner では全件 skip |
| `$262.createRealm` (built-ins 先頭 30) | 4 | 26 | 旧 runner では `$262 is not defined` で全件 fail |
| `assert.throws` (Array/prototype 先頭 30) | 5 | 25 | 旧 runner では全件 skip |

残りの失敗は主に既存のランタイム側ギャップ (callable object の `typeof` が
`"function"` にならない、`Object.prototype.hasOwnProperty` 未実装、strict の
`this` 束縛、realm 分離、`ArrayBuffer` detach の実効化、未対応 include) による。
これらは本変更のスコープ外 (意味論変更を伴うため)。

## 低メモリビルド

```bash
CARGO_TARGET_DIR=/mnt/e/starail-target-test262-harness-compat \
CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
cargo test -j 1 --test test262_harness
```

Windows ネイティブの場合:

```powershell
$env:CARGO_TARGET_DIR='E:/starail-target-test262-harness-compat'
$env:CARGO_BUILD_JOBS='1'; $env:CARGO_PROFILE_DEV_DEBUG='0'; $env:CARGO_INCREMENTAL='0'
cargo test -j 1 --test test262_harness
```
