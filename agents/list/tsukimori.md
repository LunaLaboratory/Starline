# tsukimori

- 固有名: [tsukimori](agents/list/tsukimori.md) (v1)
- 担当: Starail runtime ES2022 module conformance 拡張 (subagent)。
- 作業領域: worktree `E:/starail/worktrees/modules-namespace-conformance`、ブランチ `modules-namespace-conformance`、起点 `integration-round2` @ `a3720572`。
- 焦点: namespace exotic object / live bindings / export * と曖昧解決 / default export / cyclic TDZ / dynamic import / top-level await と Promise の連携。
- 規約: AGENTS.md に従い、cmdlog / agents-log / CHANGELOG へ追記、毎ターン commit、push なし、他 worktree に触れない。低メモリ設定 (CARGO_BUILD_JOBS=1 / CARGO_PROFILE_DEV_DEBUG=0 / CARGO_INCREMENTAL=0 / -j 1) で検証。
- 登録: 2026/11/30/(utc+9)/03/26/29
