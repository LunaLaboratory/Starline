# kozue (v1)

- Starail runtime (bang-runtime / starail-engine) の ES2022 Array 残余適合担当 (subagent)。
- 範囲: sort comparator/stability, copyWithin/fill/reverse, Array.from/fromAsync,
  species constructor 処理, 汎用 length 強制, holes と反復中の変更。
- worktree: `E:/starail/worktrees/array-conformance-remaining`、branch `array-conformance-remaining`、
  起点 `integration-round2` @ `a3720572`。
- Iterator helpers は他ブランチ所有のため触らない。以降この名で記録する。
