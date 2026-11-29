# ES2022 async/await 残意味論 (branch async-await-remaining)

起点: `integration-round2` @ `a3720572`。担当: [kagetsu](../../agents/list/kagetsu.md)。
generator 由来の async (`generator-async-conformance`) とは重複しない範囲を担当する。

## 実装内容

### 1. thenable 同化 (`Op::Await`, `vm.rs`)
- `await v` の `v` が Promise でない場合、まず `check_thenable` で `Get(v, "then")` を分類する。
  - getter が投げた例外: その例外で reject した内部 Promise を作り、再開時に throw として渡す。
  - thenable: 内部 Promise を `promise_resolve` に渡し、`Microtask::Thenable` で `.then` を呼ばせる。
  - 非 thenable: 従来どおり素の値として扱う。
- 同化用に作った内部 Promise は `handled = true` としてマークし、誤った unhandled rejection を防ぐ。

### 2. rejection / 例外伝播
- `Promise` executor (`Builtin::PromiseCtor`) が投げた例外は同期的に再スローせず、
  生成した Promise をその理由で reject する。
  - 呼出し中は外側フレームの catch ハンドラを一時的に隠し (バリア)、
    例外が呼出元の `try` へ漏れないようにする。呼出し後は frames / stack を復元する。
  - executor が呼出可能でない場合は同期 TypeError (仕様どおり)。
- 既に reject 済みの Promise を `await` した場合も `handled` を立て、
  `try/catch` で回収しても unhandled として報告されないようにした。

### 3. ネスト式の await
- `await (await g()) + (await 3)` / `await g(await h(2))` / 配列リテラル・論理式内の `await`
  は、generator の `resume_stack` / `resume_frames` 境界を共有する既存機構で動作する。
  回帰テストで確認 (ネスト呼出し・配列・論理式)。

### 4. async 関数のコンストラクタ / 呼出し
- `new (async function(){})()` は TypeError (`is_async` を constructor 判定から除外)。
- `async function f(){ return v }` は v で解決した Promise を返し、
  `throw e` は e で reject した Promise を返す (await 後の throw も含む)。

### 5. Promise サブクラス species / executor
- `Promise` コンストラクタに `Symbol.species` getter (`this` を返す) を導入。
- `promise_species_ctor` / `new_promise_capability` / `promise_species_capability` を新設:
  - `SpeciesConstructor(value, %Promise%)` を解決し、`new C(executor)` で capability を作る。
  - executor は内部 builtin `PromiseCapabilityExecutor` で、渡された resolve/reject を
    receiver へ保存する。
  - `class P extends Promise {}` は静的 `[[Prototype]]` をまだ持たないため、
    `func_super` チェーンから既定 species (= P 自身) を補完する。
  - species が非 constructor / capability が Promise を返さない場合は TypeError。
- `Promise.resolve` / `Promise.reject` は明示的な `this` を見る
  (`do_call_with_this` → `current_builtin_this`)。`this` がコンストラクタなら capability を使う。
  `Promise.resolve(p)` は p の constructor が this と同じなら p をそのまま返す。

## テスト

`crates/starail-engine/tests/async_await_remaining.rs` に 20 件追加 (全件 green)。
低メモリ設定 (`CARGO_BUILD_JOBS=1` / `CARGO_PROFILE_DEV_DEBUG=0` / `CARGO_INCREMENTAL=0` /
`cargo -j 1`) で `cargo test` を実行。

全テストスイートには起点コミット由来の既知失敗 12 件がある
(date 8 / gc_stress 1 / object_reflect_conformance 1 / test262_harness 2 /
typedarray_conformance 1)。これらは pristine な `a3720572` でも同一に失敗することを確認済みで、
本ブランチの変更による回帰ではない。
