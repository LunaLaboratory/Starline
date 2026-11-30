# crash31-05: Test262 Promise/async ES2022 適合計画

## 対象 / 除外

- 対象: `test/built-ins/Promise` の ES2022 相当 (capability, all/race/allSettled/any, then/catch/finally, thenable adoption, async マイクロタスク順序)。
- 除外: ES2024+ の `Promise.withResolvers`, `Promise.try`, `Promise.allKeyed` / `raceKeyed` / `anyKeyed` / `allSettledKeyed` (本リポジトリの ES2022 方針に従い実装しない)。

## ベースライン (事前レポート)

`dev/bang-runtime/reports/reeval-20261130/test262-promise.md` @ 2026/11/30 01:44:
- pass 14 / fail 142 / skip 576。
- ただし本ブランチ (`crash30/08-async-await`) は harness-compat / Builtin プロパティアクセス / executor 例外吸収 等を取り込んでおり、上記は古いスナップショット。実測を `reports/crash31-05-async-promise/` に出力して差分を取る。

## 失敗分類 (ES2022 -focus)

| ファミリ | 代表テスト | 原因 | 対応 |
|---|---|---|---|
| capability | `all/ctx-ctor.js`, `prototype/then/ctor-custom.js` | combinator / then が `this` の NewPromiseCapability を使わず `new_pending_promise()` を返す | combinator で `this` 能力を使う |
| combinator | `all/invoke-then.js`, `*/invoke-resolve.js` | 要素を内部 Promise への reaction に変換しており、要素の `then` を直接 Invoke しない。resolve/reject 要素関数の arity も 0 | 要素ごとに `Invoke(item, "then", [ok, err])` を同期実行、arity を 1 に |
| thenable | `resolve/resolve-prms-cstm-then.js`, `get then once` 系 | Promise オブジェクトの `then` 独自プロパティが組込みメソッドに隠される。`Microtask::Thenable` がジョブ実行時に `then` を再取得する | 独自プロパティを優先、`then` をジョブへ保持 |
| ordering | `*/resolve-before-loop-exit.js`, async 再開 | thenable adoption と async 再開のキュー順 | 単一 FIFO マイクロタスクキューを維持 (既存) し回帰テストで固定 |

## 実装ステップ

1. `get_member`: Promise オブジェクトの then/catch/finally は `fields` に同名がある場合は独自プロパティを優先。
2. `Microtask::Thenable` に `then` 値を保持し、ジョブでは再取得せず保持値を call (ES2022 `PromiseResolveThenableJob`)。
3. `get_member` に `Value::Method` の name/length/call/apply/bind 対応を追加 (resolve/reject 要素関数の arity=1 を観測可能に)。
4. combinator: `this` から capability を生成し、各要素へ直接 `Invoke("then")` 、同期 throw 時は rejectElement を呼ぶ。
5. 回帰テスト `tests/promise_es2022_t262.rs` を追加し、対象 84 件 + full cargo + Test262 Promise で検証。

## 検証コマンド (すべて crash30_cargo_slot.sh 経由)

- target: `/mnt/e/starail-target-crash31-05-async-promise-t262`
- `cargo test --manifest-path .../Cargo.toml -j 1 --no-fail-fast`
- Test262: `T262_NO_BUILD=1` で `scripts/test262-promise.sh`、report は `reports/crash31-05-async-promise/`。
