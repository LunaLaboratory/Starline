# commit skill

AGENTS.md制約7-8の運用。

## ルール

- 1ターン1回以上commit。
- `git add` は自分の作業領域のみ。`git add -A` はユーザーが明示した時のみ。
- commit前に `git status --short` で範囲確認。
- メッセージは要約+範囲。例: `Add rpi-ssh skill (skills/rpi-ssh)`。
- 共通ファイル (`CHANGELOG.md`, `agents/docs/cmdlog.md`, `agents/docs/agents-log.md`) は追記専用。コンフリクト時はrebase優先、破棄しない。
- pushは大きな区切り・デバッグ必要時のみ。

## 手順

```powershell
git status --short
git add <own paths>
git commit -m "<what> (<scope>)"
git log --oneline -3
```

commit内容は逐一 `CHANGELOG.md` のUnreleasedに1行追記してからcommitに含める。
