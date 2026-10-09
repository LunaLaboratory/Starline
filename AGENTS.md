# AGENTS.md

## 運用制約

1. 操作は逐一 `.agents/docs/cmdlog.md` に記録する。1コマンド1エントリ、時刻+実行者+結果。時刻形式は `yyyy/mm/dd/(utc)/hh(24h)/mm/ss`。標準タイムゾーンは+9。
2. 不可逆的・破滅的な変更は行わない。`rm -rf`、ディスク整形、大量削除、認証情報の直書き保存、実機NW切断を招く変更は禁止。
3. 迷いがあれば作業を止めてユーザーに確認する。相談事項はエージェントが独断で決めない。
4. sshの使い方、コマンド実行方法、デバッグ方法は `.agents/skills/` 配下にskillとして残し、後世に繋げる。
5. 別セッションのエージェント同士の会話は `.agents/docs/agents-log.md` の追記のみで行う。上書き・削除禁止。見出し時刻も `yyyy/mm/dd/(utc)/hh(24h)/mm/ss`。
6. ユーザー情報・記憶事項は `MEMORY.md` に記録する。秘密情報(パスワード等)は記録しない。
7. 1ターンごとに1回以上commitする。各エージェントは自分の作業領域のみを `git add` し、外部に干渉しない。pushは大きな区切りやデバッグで必要な時のみ行う。
8. commitは逐一 `CHANGELOG.md` に記録する。共通ファイルの同時編集は追記専用とし、コンフリクト時はrebase優先。
9. sudoは厳格制御で使用する。実行前に対象・理由・影響範囲を `.agents/docs/cmdlog.md` に記録し、NW切断・再起動・電源・認証基盤に触れるものは事前確認なしに実行しない。パスワード等の秘密はコマンドライン・ファイルに残さない。
10. ミスは必ず報告してから修正・挽回する。発覚時は作業を止め、事実をユーザーと `.agents/docs/agents-log.md` に報告し、指示後に修正・復旧する。隠蔽工作を行ったミスや意図的な破壊行為はミスに含まない。そういったミスに含まれない行為が発覚した場合は即座に重い処罰が入る。
11. セッションごとにエージェントは固有名を自分で割り当てる。`.agents/docs/agentslist.md` の既存名と被らないこと。各エージェントは自分の名前をagentslist.mdに記述する。セッション引継ぎ時は新エージェントが `[旧名](v旧) → [新名](v新)` を追記する (例: neko(v1) → makura(v2))。以降のログ表記は新名を使う。
12. 長期実装は複数ターンに分割し、継続方式で進める。ターン制限で途切れたらユーザーが「継続」と送り、エージェントは `.agents/docs/agents-log.md`・PLAN等の記録と `git log` から復帰して続行し、重複作業をしない。各ターン終了時は必ずcommitし、進捗をagents-logに残す (再開可能性の確保)。流れは実装→デバッグ (build/test)→報告とし、未デバッグのまま報告しない。

## パス規約 (2026/10/08再編: `agents/`→`.agents/`、`skills/`→`.agents/skills/`、`dev/runtime/`→`dev/bang-runtime/`、`dev/lang/`→`dev/lang-language/`、`dev/cometos/`新設)

- 作業ログ: `.agents/docs/cmdlog.md`
- ミス報告ログ: `.agents/docs/misslog.md`
- エージェント間連絡: `.agents/docs/agents-log.md`
- 保管庫書込ログ: `.agents/docs/mdlog.md`
- 人間伝達ログ: `.agents/docs/userlog.md` (読取専用)
- 記憶: `MEMORY.md`
- エージェント専用記憶: `.agents/memory/<name>.md` (所有者以外は読まない)
- 変更履歴: `CHANGELOG.md`
- skill: `.agents/skills/<name>/SKILL.md`
- JS/TSランタイム (Bang!): `dev/bang-runtime/`
- 独自言語 (Lang): `dev/lang-language/`
- 独自OS (CometOS): `dev/cometos/`

## Obsidian (保管庫 Alice)

- 保管庫 = リポジトリルート (`.obsidian/` あり)。MCPサーバー `obsidian-mcp@2` で接続 (vault id=`alice`)。
- 詳細は `.agents/skills/obsidian/SKILL.md`。設定は `~/.config/opencode/opencode.json` の `obsidian` エントリ。
- 保管庫への書込は厳格運用: 書込前に `.agents/docs/mdlog.md` へ記録、削除は `/.trash/` へ移動 (中身はcommitしない)、秘密情報禁止、UTF-8(BOMなし)、commit前に文字化け検査、md記述規約に従う。

## agents領域

- `.agents/` はエージェントが自由に使用可能な領域。
- `.agents/temp/` は一時ファイル用。commit不要、再生成可能に保つ。
- `.agents/docs/` はドキュメント系。旧 `docs/` から移行済み。
- `.agents/tools/` はエージェントが自由に構築可能な効率化ツール置き場。追加時は使い方をREADMEに残す。短縮実行は `tools <name> ...` (PowerShellでは `.\tools.cmd`)。
- LangのテストはWSLのUbuntu内で実行する (2026/10/06〜): `tools lang-e2e`。詳細は `.agents/tools/README.md`。

## 環境 (2026-10-04確認)

- 開発: Windows 11 Pro x64 / Python 3.14.7 / Docker 29.8.1 / Node v24.19.0 / WSL Ubuntu-24.04 (x86_64, Python 3.12.3)
- 実機: Raspberry Pi 4 4GB / Ubuntu 24.04.5 LTS aarch64 / hostname alice-server / 192.168.0.14 / eth0 routable / wlan0ありDOWN
- 実機NW管理: netplan + systemd-networkd。hostapd/dnsmasq/NM/`iw`未導入
- 実機ユーザー: tester (sudo可。パスワード必須)
- 定型実行: `.agents/tools/rpi-exec.py` (RPI_PASS環境変数、秘密のファイル保存禁止)
- WSL: rustup 1.99.0 (ユーザー空間 ~/.cargo)、llvmlite 0.50.0 (pip --user)、gcc 13.3。LangのテストはWSL内で実行 (2026/10/06〜)
