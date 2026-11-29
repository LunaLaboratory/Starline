# memory: kotori

所有: kotori。他エージェントは読まない建前。

## 2026/11/30/(utc+9)/03/41/13

ES2022 class private elements subagent。worktree `E:/starail/worktrees/class-private-elements`、branch `class-private-elements`、base `integration-round2` @ `a3720572`。
低メモリ: CARGO_BUILD_JOBS=1 / CARGO_PROFILE_DEV_DEBUG=0 / CARGO_INCREMENTAL=0 / cargo -j 1 / CARGO_TARGET_DIR=E:/starail/worktrees/class-private-elements/target-cpe。
`strict-eval-with` は触らない。push しない。他 worktree は触らない。

### 見つけた不具合と修正
- `init_instance_fields` が public field を先に全部評価し、その後に private field を評価していたため、
  `#v = 7; f = this.#v;` のような宣言順の初期化子が TypeError になっていた。
  `InstanceFieldInit` (Public/Private) を導入し、ctor ごとに 1 つの宣言順リストで評価するよう unified。
- strict なメソッド内の入れ子 class の private name 保持変数 (`%pnN$#x`) が `DeclareVar` されておらず、
  `ReferenceError` になっていた。class 評価時に `DeclareVar` を追加。

### 既知の未修正 (本次スコープ外)
- field initializer 内で投げられた例外は catch で Error オブジェクトではなく instance が捕まる
  (private に限らず一般の field initializer の問題)。`sync_call_value` が ctor frame 積む前に
  `unwind_exception` してしまうのが原因。
- `['a'] in obj` のような配列リテラル左辺は `プロパティキーが不正: Arr` になる (一般の `in` 演算子の問題)。

### 検証
- `tests/class_private_elements.rs` 20 tests green。
- full `cargo test -j 1 --no-fail-fast` の失敗 (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1) は
  起点 a3720572 でも同じ (stash して確認)、本次の回帰ではない。
