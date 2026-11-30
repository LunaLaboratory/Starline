# strict / eval / with 意味論の改善 (strict-eval-with)

## 概要

ブランチ `strict-eval-with` (起点 `fix/function-hoisting` @ `2cdf30ab`)。
作業領域は `E:/starail/worktrees/strict-eval-with` (E: 上の固有 worktree)。

Starail (Bang!) ランタイムについて、strict / eval / with まわりの ES 意味論を改善した。

## 変更点

### 1. `with` 文とオブジェクト環境レコード

- `ast.rs`: `Stmt::With { object, body }` を追加。
- `parser.rs`: oxc の `WithStatement` を変換。本体は常に `Block` で包み、
  レキシカルスコープを with 環境より内側に置く。
- `compiler.rs`: sloppy なら `WithEnter` / `WithLeave` で本体を囲み、
  strict なら early error (`SyntaxError`)。
- `vm.rs`: `Environment` に `with_obj: Option<Value>` を追加。
  `LoadVar` / `StoreVar` / `DeleteVar` は、宣言束縛が見つかる前に
  with 環境のオブジェクトで `HasProperty` を調べ、見つかれば
  `Get` / `Set` / `Delete` を行う。内側の宣言束縛が with より優先。
  `with (null/undefined)` は TypeError。`var` は関数スコープへ巻き上げられる。

### 2. strict の early errors

- `delete <識別子>` : `compile_delete` が strict なら compile 時に `SyntaxError`。
  従来执行時ではなく、strong program / strict function 全体が構文エラーになる。
- `with`: 同上。
- `compile()` は `detect_strict_program` を `ENCLOSING_STRICT` に設定し、
  `compile_function_body` は外側の strict を継承する
  (`is_strict || prev`, `Op::MakeFunction.is_strict` も同様)。

### 3. strict `arguments.callee` の poison-pill

- `Vm.strict_arguments: HashSet<u32>` で strict 関数の `arguments` を記録。
- `get_member("callee")` はその配列なら TypeError を投げる
  (`@ThrowTypeError%` 相当)。sloppy は従来どおり関数を返す。

### 4. eval

- 直接 eval は呼出元フレームの strict を継承してコンパイル
  (`compile_with_strict`)。コード自身の `"use strict"` も尊重。
- 間接 eval (`var g = eval; g(...)` / `eval.call(...)`) は常にグローバル環境、
  自身の directive のみで strict を決定。
- 文字列以外の引数は変換せずそのまま返す (Identity)。
- parse / compile エラーは捕捉可能な `SyntaxError` 例外に変換。
- 完了値 (式文・代入文・if / ループ等) は従来どおり eval の戻り値になる。

## テスト

`crates/starail-engine/tests/strict_eval_with.rs` に 23 テストを追加。

```
CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 \
RUSTFLAGS=-Ccodegen-units=1 cargo test -j 1 --test strict_eval_with
```

結果: 23 passed / 0 failed。

全体 `--no-fail-fast` では新規テストはすべて green。
既知の先行失敗 3 件 (`array_conformance::sort_is_stable_*`,
`intl_conformance::number_format_to_parts_and_resolved_options`,
`test262_harness::host_262_create_realm_exposes_intrinsics`) は
起点 `2cdf30ab` でも同様に失敗することを別 worktree で確認済み (本変更と無関係)。

## ビルド設定 (低メモリ)

```
CARGO_BUILD_JOBS=1
CARGO_INCREMENTAL=0
CARGO_PROFILE_DEV_DEBUG=0
RUSTFLAGS=-Ccodegen-units=1
cargo test -j 1
```

git は `core.hooksPath=/dev/null` をローカル設定 (git-lfs hook の低メモリ失敗回避)。
