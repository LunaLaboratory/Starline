# Test262 `other` 高頻度小規模修正 (2026/11/30)

- 担当: [mizuho](agents/list/mizuho.md) (subagent)
- worktree / branch: `E:/starail/worktrees/test262-hotfixes` / `test262-hotfixes`
- 起点: `0bc77559`
- 入力: `dev/bang-runtime/reports/reeval-20261130/test262-classification.md` の `other` 2886 件
- 狙い: `TypeError: undefined is not a function` (1168) / `Cannot read properties of undefined` (329) /
  `assert.sameValue` 不整合 (215 + 103) のうち、**欠落組み込みが直接原因**のものを小規模に補完する。
- 除外: Date / Function-Class / JSON / TypedArray / Iterator の各担当エージェントが対応中の領域。
  (`Iterator is not defined` 126 / `Date is not defined` 98 / `Function is not defined` 64 等は触らない)

## 修正一覧

| # | 修正 | 種別 | 主な原本エラー | 対象ディレクトリ |
|---|------|------|----------------|------------------|
| 1 | `Object.create(O, properties)` を新設。`null` 也要明示的に `__proto__` を格納し既定 proto へのフォールバックを防止。`properties` は own enumerable descriptor として定義。 | 欠落静的メソッド | `undefined is not a function` / `assert.sameValue failed: undefined !== function (typeof(Object.create))` | `Object/create` |
| 2 | `Object.is(a, b)` を新設 (既存 `same_value`: NaN 同値、+0/-0 区別を再利用)。 | 欠落静的メソッド | `undefined is not a function` | `Object` 全般 |
| 3 | `Object.defineProperties(O, descriptors)` を新設 (既存 `define_property` を再利用)。 | 欠落静的メソッド | `assert.sameValue failed: undefined !== function` | `Object/defineProperties` |
| 4 | `String.fromCharCode(...)` を新設 (各引数を ToUint16 / `rem_euclid(65536)`)。 | 欠落静的メソッド | `undefined is not a function` | `String/fromCharCode` |
| 5 | `String.fromCodePoint(...)` を新設 (範囲外は RangeError、 astral はサロゲートペア)。 | 欠落静的メソッド | `undefined is not a function` | `String/fromCodePoint` |
| 6 | `String.prototype.concat` を文字列プリミティブのメソッド解決と proto 上の関数値の両方で公開。 | 欠落プロトタイプメソッド | `undefined is not a function` | `String/prototype/concat` |
| 7 | `BigInt.asIntN(bits, value)` / `BigInt.asUintN(bits, value)` を新設 (2 の補数 wrap、bits=0 → 0n)。 | 欠落静的メソッド | `undefined is not a function` | `BigInt/asIntN`, `BigInt/asUintN` |
| 8 | `Object.assign` が文字列ソースの index プロパティ (UTF-16 コードユニット) をコピーするよう修正。 | `assert.sameValue` 不整合 | `assert.sameValue failed: undefined !== 1` | `Object/assign` |

## 変更ファイル

- `crates/starail-engine/src/gc.rs`: `Builtin` に 8 種別を追加、`module()` へ分類追加。
- `crates/starail-engine/src/vm.rs`: 組み込み導入、`get_member` の文字列分岐、
  `object_builtin` / `call_method` のディスパッチ、`ObjectAssign` の文字列ソース処理。
- `crates/starail-engine/tests/test262_hotfixes.rs`: 8 件の回帰テスト (新規)。

## 検証 (低メモリ設定)

- ビルド / テスト: `CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0`
  + `cargo test -j 1`。`CARGO_TARGET_DIR=/mnt/e/starail-hotfixes-target` (WSL)。
- 新規テスト: 8/8 pass。既存スイート: 全件 green
  (既知の事前失敗 `string_regexp_edge::named_groups_and_indices_in_exec_and_match_all` は
  起点 `0bc77559` でも再現するため `--skip` で除外、変更による回帰ではない)。

### Test262 対象ディレクトリの FAIL 件数 (再評価レポート比)

| ディレクトリ | 修正前 FAIL | 修正後 FAIL | 差分 |
|--------------|------------:|------------:|-----:|
| `Object/create` | 252 | 192 | -60 |
| `Object/defineProperties` | 277 | 182 | -95 |
| `Object/assign` | 16 | 14 | -2 |
| `String/fromCharCode` | 13 | 3 | -10 |
| `String/fromCodePoint` | 3 | 1 | -2 |
| `String/prototype/concat` | 18 | 11 | -7 |
| `BigInt/asIntN` | 6 | 5 | -1 |
| `BigInt/asUintN` | 6 | 5 | -1 |
| **合計** | **591** | **413** | **-178** |

※ 分母の skip 方針 (`assert.throws` / module / async / 追加 harness) は再評価時と同一。
修正後のカウントは `agents/temp/reports/*.md` (再生成可能、commit 対象外) に記録。

## 未対応 (意図的にスコープ外)

- `Object.prototype.hasOwnProperty` / `toString` / `valueOf` 等のプロトタイプメソッドは未実装。
  これらは値側の `get_member` で一部代替されているが、関数値として取り出す tests は失敗する。
  別タスクで `this` 束縛の仕組みと合わせて対応すべき。
- `String.prototype.concat` を関数値として取り出した場合の `this` は現フレームの `this` に
  フォールバックするため、任意オブジェクトへ代入して呼ぶ旧 Sputnik 系テストは一部失敗が残る。
  これは VM の組み込み関数への `this` 受け渡し改善が必要で、本修正の範囲外。
- harness (`$262`) / Modules / Proxy / Atomics / Intl / TypedArray / UTF-16 は各担当領域のため未着手。
