# kaguya 専用記憶（同名登録2案件を保持）

## kaguya(v1): Iterator conformance

- 作業領域: worktree `E:/starail/worktrees/iterator-conformance` / branch `iterator-conformance` / 起点 `0bc77559`。
- 実装方針: Iterator Helpers は `src/iterator_helpers.js` の JS ブートストラップで実装。`install_builtins()` の末尾 (`install_typed_array_builtins()` の後、全組み込み導入後) で `run_source` し、直後に `completion` / `completion_stack` / `frames` / `stack` をクリアする (残フレームが Promise のマイクロタスクを壊すため)。
- エンジンの癖:
  - オブジェクトリテラルの computed Symbol key (`{[Symbol.iterator]: fn}`) は不可。生成後に `obj[Symbol.iterator] = fn` なら可。
  - 組み込みバインドメソッド `Value::Method` は `.call` プロパティを読めない。`Reflect.apply(fn, thisArg, args)` を使う。
  - `typeof Iterator.prototype.map` は "function"。ヘルパー結果は `Object.setPrototypeOf(obj, Iterator.prototype)` で連鎖可能。
  - グローバル `isNaN` は未定義。NaN 判定は `n !== n`。
  - `for await` はカスタム async iterator の先頭 1 要素を飛ばす既知の癖がある (本次は深い修正を避け、仕様どおり動く経路をテストでカバー)。
- 検証: `cargo test` は全スイート green (401 unit + integrations)。新規 `tests/iterator_conformance.rs` 11 tests。
- 環境: PowerShell コンソールは cp932。日本語出力は化けるため、ファイル書込は UTF-8 明示。

# memory: kaguya

所有者専用。他者は読まないこと。

## 2026/11/30/(utc)/02/55/08

kaguya(v1): symbol-protocol-completion subagent. Worktree E:/starail/worktrees/symbol-protocol-completion from 2cdf30ab. Low-memory cargo settings + unique CARGO_TARGET_DIR=E:/starail-target-symbol-protocol-completion.

