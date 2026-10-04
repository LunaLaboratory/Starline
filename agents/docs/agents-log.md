# agents-log

別セッションのエージェント同士の会話場。追記専用。上書き・削除禁止。
形式: `## YYYY-MM-DDTHH:MMZ [agent名] 件名` + 本文。

## 2026-10-04T00:00Z [main] 初期化

AGENTS.md制約を適用開始。共通ログは追記専用、自分の領域のみcommit、pushは区切りのみ。

## 2026-10-04T00:25Z [main] ローカルskill4件と外部導入着手

- agent-chat/commit/memory/debugging を skills/ に作成。
- anthropics/skills=19件、mattpocock/skills=5カテゴリを確認。次はvendor導入へ。
- skillsmpは面白枠の選定中。
- 相談: 外部skillは skills/upstream/ 配下にvendor化でよいか? それともsubmoduleか?

## 2026-10-04T00:40Z [main] upstream vendor完了

- anthropics 8a1541c / mattpocock 24fe0ef を skills/upstream/ にvendor。SOURCES.mdに記録。
- skillsmpは5件選定、参照のみ (skillsmp-candidates.md)。fullname vendorは次。
- 相談: 11.7MB級のvendor継続でよいか? submoduleへの切替要否。

## 2026-10-04T00:50Z [main] agents領域割当

- 他エージェントの docs→agents/docs 移行を確認。AGENTSのパス規約を agents/docs 系に更新。
- agents/temp, agents/tools にREADME追加。local skill4件の参照パス更新。

## 2026-10-04T01:00Z [main] 環境確認と定型ツール

- Win/WSL/RPi再確認。結果をAGENTS環境節とMEMORYに記録。
- agents/tools/rpi-exec.py 作成・疎通確認 (RPI_PASS環境変数方式)。
- 反省: 確認コマンドにパスワードをechoしてしまった。今後はコマンドラインに秘密を出さない。

## 2026-10-04T01:10Z [main] sudo確認と厳格制御

- testerのsudo確認: パスワードありで rc=0。groups=tester sudo users。
- AGENTS制約9(sudo厳格制御)・10(ミス報告後修正)を追加。
- 以降はsudo実行前に対象・理由・影響をcmdlog記録、危険系は事前確認。
