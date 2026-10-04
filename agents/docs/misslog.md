# misslog

ミス報告専用。追記のみ。隠蔽・意図的行為はここではなく直接ユーザー報告。

## 2026/10/05/(utc)/03/35/00 [main] PowerShell既定エンコーディングで3件文字化け

- 事実: タイムスタンプ形式変換をPowerShell `Set-Content`(エンコーディング未指定)で実行し、日本語が文字化け。`check-encoding.py`で3件NG検出。
- 影響: 作業ツリーの `agents/docs/cmdlog.md`、`agents/docs/agents-log.md`、`skills/agent-chat/SKILL.md`。commit前だったためHEAD無事。
- 原因: Set-Contentの既定エンコーディングがUTF-8でなかった。
- 復旧: `git checkout`でHEADから復旧→Python UTF-8明示で変換し直し→check-encodingでOK確認。
- 再発防止: `agents/tools/check-encoding.py`作成。テキスト書き換えはPython UTF-8明示かeditツールのみで行う。
