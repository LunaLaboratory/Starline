# amane-classify

- 名前: [amane-classify](agents/list/amane-classify.md)(v1)
- 役割: Starail / Bang! runtime の ES2022 Test262 失敗分類サブエージェント
- Worktree: `E:/starail/worktrees/es2022-fail-classify`
- Branch: `es2022-fail-classify`
- Base: `integration-round2` @ `0116944e`
- 対象: `dev/bang-runtime/reports/reeval-integrated-20261130/` の統合レポート
- 成果物:
  - `agents/docs/es2022-failure-classification.md`
  - `dev/bang-runtime/reports/reeval-integrated-20261130/test262-failure-classification.json`
- 制約: 分析・報告のみ。Cargo/Test262 は実行しない。push しない。他 worktree に触れない。ES2022 達成を主張しない。
- 再開: 専用記憶 `.agents/memory/amane-classify.md`、`agents/docs/agents-log.md`、分類 JSON の検証結果を確認する。
