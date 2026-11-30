# crash31-11

- 固有名: [crash31-11](crash31-11.md) (v1)
- 種別: subagent (Starail runtime BigInt Test262 適合性担当)
- worktree: `E:/starail/worktrees/crash31-11-bigint-t262`
- branch: `crash31/11-bigint-t262` (起点 `crash30/04-bigint` @ `b0ed4905`)
- 専用記憶: `.agents/memory/crash31-11.md` (`tools memory crash31-11 read/write`)
- 担当範囲: `dev/bang-runtime/` の BigInt 意味論 (coercion / arithmetic / comparison / asIntN / prototype / descriptor)。Test262 `test/built-ins/BigInt` 部分集合の失敗分類と修正、回帰テスト追加。
- ビルド規約: 全 cargo/rustc/go は `crash30_cargo_slot.sh` 経由。専用 target は `/mnt/e/starail-target-crash31-11-bigint-t262`。push しない。
- 以降のログ表記は `[crash31-11](agents/list/crash31-11.md)` を使う。
