# mdlog

保管庫への書込前ログ。追記専用。書込より先に記録すること。
形式: `| 時刻(yyyy/mm/dd/(utc+9)/hh/mm/ss) | 実行者 | 対象 | 操作 | 理由 |`

| 時刻 | 実行者 | 対象 | 操作 | 理由 |
|---|---|---|---|---|
| 2026/11/29/(utc+9)/18/07/00 | kasumi | agents/docs/descriptor-flags.md | 新規作成 (UTF-8, BOMなし) | ディスクリプタフラグ実装の正確な制限を記録するため |
| 2026/11/30/(utc+9)/20/36/12 | [amane-cov](agents/list/amane-cov.md) | agents/list/amane-cov.md, agents/docs/agentslist.md, .agents/memory/amane-cov.md, agents/docs/cmdlog.md, agents/docs/agents-log.md, CHANGELOG.md | 新規作成・追記 | ES2022 Test262 coverage wave1 サブエージェントの identity・専用記憶・操作記録を初期化するため |
| 2026/11/30/(utc+9)/20/36/12 | [amane-cov](agents/list/amane-cov.md) | dev/bang-runtime/scripts/test262-coverage-*.py, dev/bang-runtime/scripts/test262-coverage-wave1.sh, dev/bang-runtime/scripts/README-test262.md, dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1/ | 新規作成・追記 | 凍結 manifest の未評価路径を再現可能に分割・実行し、raw結果と union coverage を記録するため |
