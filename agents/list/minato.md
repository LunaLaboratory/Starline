# minato (v1)

Starail runtime (`dev/bang-runtime/crates/starail-engine`) の
SharedArrayBuffer / Atomics 拡張担当 (subagent)。

- worktree: `E:/starail/worktrees/atomics-full`
- branch: `atomics-full`
- 起点: `fix/function-hoisting` @ `392f7f30`
- 担当範囲: 待機状態機械 (wait/notify/waitAsync)、BigInt64/BigUint64 Atomics、
  SeqCst 近似、growable SAB、ディスクリプタ / @@toStringTag、決定的テストと制約文書。
- ビルドは WSL メモリ圧迫回避のため `CARGO_BUILD_JOBS=1` /
  `CARGO_PROFILE_DEV_DEBUG=0` / `CARGO_INCREMENTAL=0` / `cargo -j 1` を使用する。
