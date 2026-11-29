# Starail Test262 カテゴリレポート

`test262-<category>.md` は各カテゴリの Test262 実行結果。`test262-summary.md` は集計。
`run-all.log` は実行時ログ (進捗行含む)。

生成元: `../scripts/test262-<category>.sh` (`../scripts/README-test262.md` 参照)。

## 対象カテゴリとディレクトリ

| レポート | カテゴリ | test262 ディレクトリ |
|----------|----------|----------------------|
| `test262-symbol.md` | Symbol | `test/built-ins/Symbol` |
| `test262-regexp.md` | RegExp | `test/built-ins/RegExp` |
| `test262-string.md` | String | `test/built-ins/String` |
| `test262-object.md` | Object | `test/built-ins/Object` |
| `test262-reflect.md` | Reflect | `test/built-ins/Reflect` |
| `test262-iterator.md` | Iterator | `test/built-ins/Iterator` |
| `test262-promise.md` | Promise | `test/built-ins/Promise` |
| `test262-modules.md` | Modules | `test/language/module-code` (module flag は skip _policy) |
| `test262-bigint.md` | BigInt | `test/built-ins/BigInt` |
| `test262-proxy.md` | Proxy | `test/built-ins/Proxy` |
| `test262-typedarray.md` | TypedArray | TypedArray + ArrayBuffer / DataView / SharedArrayBuffer / Atomics |
| `test262-log.md` | core | statements / expressions (旧来の既定セット) |

## 読み方

- `negative:` 付きテストは「エラーが出れば pass」(phase は近似判定)。
- `skip` の内訳: `throws` = `assert.throws` 使用、`harness` = assert.js/sta.js 以外の harness 必要、`flag` = module/async。
- FAIL 行は先頭 1 行のエラーを抜粋。詳細は test262 のテストファイルと `run_file --test262` の出力を参照。
- 本レポートは実行・集計のみで、ランタイム意味論 (`src/`) の変更を伴わない。
