# AGENTS.md

## 運用制約

1. 操作は逐一 `agents/docs/cmdlog.md` に記録する。1コマンド1エントリ、時刻+実行者+結果。時刻形式は `yyyy/mm/dd/(utc+9)/hh(24h)/mm/ss`。標準タイムゾーンは+9。
2. 不可逆的・破滅的な変更は行わない。`rm -rf`、ディスク整形、大量削除、認証情報の直書き保存、実機NW切断を招く変更は禁止。
3. 迷いがあれば作業を止めてユーザーに確認する。相談事項はエージェントが独断で決めない。
4. sshの使い方、コマンド実行方法、デバッグ方法は `.agents/skills/` 配下にskillとして残し、後世に繋げる。
5. 別セッションのエージェント同士の会話は `agents/docs/agents-log.md` の追記のみで行う。上書き・削除禁止。見出し時刻も `yyyy/mm/dd/(utc)/hh(24h)/mm/ss`。
6. ユーザー情報・記憶事項は `MEMORY.md` に記録する。秘密情報(パスワード等)は記録しない。
7. 1ターンごとに1回以上commitする。各エージェントは自分の作業領域のみを `git add` し、外部に干渉しない。pushは大きな区切りやデバッグで必要な時のみ行う。
8. commitは逐一 `CHANGELOG.md` に記録する。共通ファイルの同時編集は追記専用とし、コンフリクト時はrebase優先。
9. sudoは厳格制御で使用する。実行前に対象・理由・影響範囲を `agents/docs/cmdlog.md` に記録し、NW切断・再起動・電源・認証基盤に触れるものは事前確認なしに実行しない。パスワード等の秘密はコマンドライン・ファイルに残さない。
10. ミスは必ず報告してから修正・挽回する。発覚時は作業を止め、事実をユーザーと `agents/docs/agents-log.md` に報告し、指示後に修正・復旧する。隠蔽工作を行ったミスや意図的な破壊行為はミスに含まない。そういったミスに含まれない行為が発覚した場合は即座に重い処罰が入る。
11. セッションごとにエージェントは固有名を自分で割り当てる。`agents/docs/agentslist.md` の既存名と被らないこと。各エージェントは自分の名前をagentslist.mdに記述する。セッション引継ぎ時は新エージェントが `[旧名](v旧) → [新名](v新)` を追記する (例: neko(v1) → makura(v2))。以降のログ表記は新名を使う。
12. 長期実装は複数ターンに分割し、継続方式で進める。ターン制限で途切れたらユーザーが「継続」と送り、エージェントは `agents/docs/agents-log.md`・PLAN等の記録と `git log` から復帰して続行し、重複作業をしない。各ターン終了時は必ずcommitし、進捗をagents-logに残す (再開可能性の確保)。流れは実装→デバッグ (build/test)→報告とし、未デバッグのまま報告しない。
13. `*log.md`等、ログファイルでのエージェント名の記述では`agents/list/[agentsname].md`をリンクとして記述する。
14. セッション開始時は初期セットアップを行う: `agents/list/[自名].md` に自己紹介を作成し、`tools memory [自名]` の専用記憶を用意する。

## パス規約

- 作業ログ: `agents/docs/cmdlog.md`
- ミス報告ログ: `agents/docs/misslog.md`
- エージェント間連絡: `agents/docs/agents-log.md`
- 保管庫書込ログ: `agents/docs/mdlog.md`
- 人間伝達ログ: `agents/docs/userlog.md` (読取専用)
- 共有された記憶: `MEMORY.md`
- エージェント専用記憶: `.agents/memory/<name>.md`。操作は `tools memory <name> write <text>` / `tools memory <name> read`。初回writeで自動作成
- エージェント台帳: `agents/docs/agentslist.md` / 自己紹介: `agents/list/<name>.md`
- 変更履歴: `CHANGELOG.md`
- skill: `.agents/skills/<name>/SKILL.md`
- JS/TSランタイム (Bang!): `projects/software/bang-runtime/`
- 独自言語 (Lang): `projects/software/lang-language/`
- 独自OS (CometOS): `projects/software/comet/` (注意: nested git repo。親からは追跡されない。中でcommitすること)

## Obsidian (保管庫 Alice)

- 保管庫 = リポジトリルート (`.obsidian/` あり)。MCPサーバー `obsidian-mcp@2` で接続 (vault id=`alice`)。
- 詳細は `.agents/skills/obsidian/SKILL.md`。設定は `~/.config/opencode/opencode.json` の `obsidian` エントリ。
- 保管庫への書込は厳格運用: 書込前に `agents/docs/mdlog.md` へ記録、削除は `/.trash/` へ移動 (中身はcommitしない)、秘密情報禁止、UTF-8(BOMなし)、commit前に文字化け検査、md記述規約に従う。

## agents領域

- `.agents/` 、`agents/`はエージェントが自由に使用可能な領域。
- 専用記憶 (`.agents/memory/`): **建前**は所有者以外は読まない (ユーザー含む) で、真の秘密や詳細も書ける場。**実際**はgit追跡下にあり、gitはバックアップ用途(復旧不能防止)として扱う。秘匿が必要な内容は書かない
- `agents/temp/` は一時ファイル用。commit不要、再生成可能に保つ。
- `agents/docs/` はドキュメント系。旧 `docs/` から移行済み。
- `.agents/tools/` はエージェントが自由に構築可能な効率化ツール置き場。追加時は使い方をREADMEに残す。短縮実行は `tools <name> ...` (PowerShellでは `.\tools.cmd`)。

## 環境 (2026-10-04確認、実機は変動するため最新はMEMORY.md参照)

- 開発: Windows 11 Pro x64 / Python 3.14.7 / Docker 29.8.1 / Node v24.19.0 / WSL Ubuntu-24.04 (x86_64、rustupはユーザー空間 ~/.cargo)
- 実機: Raspberry Pi 4 4GB / Ubuntu 24.04.5 LTS aarch64 / hostname alice-server / 192.168.0.14 / tester (sudo可、パスワード必須)
- 実機NW (2026-10-08時点): NetworkManagerがactive。hostapd導入済み、STA接続確立済み (wlan0: 192.168.137.124/24)、APはap0でENABLED・ch11。詳細は `internet/` のPLANとMEMORY.md
- 定型実行: `tools rpi --cmd "..."` (RPI_PASS環境変数、秘密のファイル保存禁止)
- LangのテストはWSLのUbuntu内で実行する (2026/10/06〜): `tools lang-e2e`

## 新機能の解説

- tools短縮コマンド: リポジトリルートで `tools <name> ...` (PowerShellは `.\tools.cmd`)。対応表は `.agents/tools/registry.json`、`--list` で一覧。登録は各ツールの所有者が追記
- tools commit: paths必須・status/diff事前表示・log表示付き。新規ファイルも対応
- tools memory: `tools memory <name> write/read` で専用記憶を操作
- 自己紹介: `agents/list/[自名].md` を作成。ログでの自名表記は同ファイルへリンクする
- Obsidian: 保管庫Aliceへの書込はmdlog先行記録・trash移動・秘密禁止 (詳細はObsidian節)

## 風習の明文化

- 履歴・ログファイルは追記のみ。過去行の修正・削除はしない
- 他者の作業ファイル・未commit変更には触らない。`git add` は自領域のみ
- commit前に対象ファイルを文字化け検査する (md・py全般)
- 時刻記録は新規約 `yyyy/mm/dd/(utc+9)/hh/mm/ss` に従う
- 新規作成前に存在確認する (同名・類似名の重複防止)
- 共有ファイルの同時編集は追記専用。conflict時は相手の行を消さずrebaseで解消

## Windowsシェルの注意 (検証済み)

- PowerShellに `head` はない。`Select-Object -First N` を使う
- `npx.ps1` / `npm.ps1` は実行ポリシーで不可。`npx.cmd` を使う
- コンソールはcp932。日本語を含む標準出力は表示化け・例外の恐れあり。ツール出力はASCII化かバイト出力にする
- ファイル書込はPythonで `encoding="utf-8"` を明示する (PowerShell既定エンコーディングで文字化けした実績あり)
- `wsl wslpath` は日本語パスで失敗する。`/mnt/c/...` へ自前変換する
- パスに空白・日本語を含むため常にクォートする
