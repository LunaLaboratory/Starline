# misslog

ミス報告専用。追記のみ。隠蔽・意図的行為はここではなく直接ユーザー報告。

## 2026/10/05/(utc)/03/35/00 [main] PowerShell既定エンコーディングで3件文字化け

- 事実: タイムスタンプ形式変換をPowerShell `Set-Content`(エンコーディング未指定)で実行し、日本語が文字化け。`check-encoding.py`で3件NG検出。
- 影響: 作業ツリーの `agents/docs/cmdlog.md`、`agents/docs/agents-log.md`、`skills/agent-chat/SKILL.md`。commit前だったためHEAD無事。
- 原因: Set-Contentの既定エンコーディングがUTF-8でなかった。
- 復旧: `git checkout`でHEADから復旧→Python UTF-8明示で変換し直し→check-encodingでOK確認。
- 再発防止: `agents/tools/check-encoding.py`作成。テキスト書き換えはPython UTF-8明示かeditツールのみで行う。

## 2026/10/06/(utc)/01/00/00 [natsune] target/ の誤コミット

- 事実: Phase 1実装の `git add dev/runtime/crates` により、cargoのビルド成果物 `dev/runtime/crates/bang-engine/target/**` 全体 (~400ファイル) がcommitされてしまった。
- 影響: リポジトリに不要な大容量ビルド成果物が混入。今後 `git status` が汚染され、pushすると重くなる。
- 原因: Rustプロジェクト用の `.gitignore` (`/target`) 未整備のまま `git add` した。
- 復旧(予定): `dev/runtime/.gitignore` (target/) 追加 → `git rm -r --cached dev/runtime/crates/bang-engine/target` → 新規commitで除去。履歴には残るが、HEADでは除去される。
- 再発防止: Rust/Go等のプロジェクトでは scaffold 時に `.gitignore` を先に配置する。
