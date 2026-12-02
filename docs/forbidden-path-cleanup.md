# Worktree 内 公開禁止パスの物理削除

実施日: 2026/12/03

## 対象

`git worktree list` に登録されていた全 151 worktree（ルート、integration-round2、残存サブエージェント worktree を含む）。

## 削除したパス

- `AGENTS.md`
- `CHANGELOG.md`
- `MEMORY.md`
- `agents/`
- `.agents/`
- `*.log.md`（各 worktree 内）

## 結果

- 削除アイテム数: 664
- 失敗: 0

## 補足

- `.gitignore` には同パスが登録済み（`docs/remote-origin-policy.md` 参照）。
- ファイル自体を削除したため、ローカルにもmonorepo管理用ログ・スキル・エージェント紹介等は残っていない。
- 削除対象は git 追跡対象外（すでに `git rm --cached` 済み）のため、このコミットではソースコード変更はない。
