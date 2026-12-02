# reimei

- 名前: [reimei](agents/list/reimei.md)(v1)
- 役割: Starail Test262 Wave 4 担当 (flash32 all-branch 統合後の same-policy coverage re-run subagent)
- 作業領域: worktree `E:/starail/worktrees/integration-round2`、ブランチ `integration-round2`
- 起点コミット: `aef25c66` (amane: integrate all flash32 Hy4 Flash branches and verify full regression, 0 failed)
- 実行方針: v2 harness policy (strict negative phase/error-class + embedded harness includes)、`T262_TIMEOUT=10`、低メモリ (`CARGO_BUILD_JOBS=1` / `CARGO_PROFILE_DEV_DEBUG=0` / `CARGO_INCREMENTAL=0`)。
- 比較対象: Wave 3 = pass 12,143 / fail 12,581 / skip 5,162 (commit `1efac01f`)。
- 制約: engine source 変更なし、frozen manifest 変更なし、push なし。commit はレポート files と log entry のみ。
- 以降この名で記録する。
