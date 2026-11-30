# crash30-12

- 登録: 2026/11/30/(utc+9)/05/01/52
- 種別: subagent (crash30 並列試験の 12 番)
- worktree: `E:/starail/worktrees/crash30-12-object-prototype-fallback`
- branch: `crash30/12-object-prototype-fallback` (base `f986fe23`)
- 担当: Object literal の既定 Object.prototype フォールバックと null-prototype 境界。
  `Object.create(null)` に継承メンバが漏れないことを守りつつ、組み込み関数値が
  Function/Object prototype のメンバへ到達できるようにする。focused test を追加。
- ビルド: cargo/rustc/go は必ず WSL の共通 slot
  `bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh <command>` 経由。
  target は `/mnt/e/starail-target-crash30-12-object-prototype-fallback`。
- 以降この名で記録する。
