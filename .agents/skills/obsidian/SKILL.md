# obsidian skill

Obsidian保管庫 Alice と MCP の接続・運用。

## 構成

- 保管庫: Alice = リポジトリルート (`.obsidian/` あり)
- MCP: `obsidian-mcp@2` (ファイル直操作型。Obsidian起動不要、Node 22+)
- 設定: `~/.config/opencode/opencode.json` の `obsidian` エントリ
- vault id: `alice`

## 使い方

```powershell
# 疎通確認 (npx.ps1 は実行ポリシーで不可のため npx.cmd を使用)
npx.cmd -y obsidian-mcp@2 doctor --vault alice=C:\Users\neko-\OneDrive\ドキュメント\GitHub\Alice
```

MCP経由では `list_mcp_resources` / `read_mcp_resource` (server: `obsidian`) で読む。
設定変更後はセッション再起動 (またはMCP再読込) が必要。
記述規約は `.agents/skills/obsidian-md/SKILL.md` に従う。

## 注意

- 書込前に対象・理由を `.agents/docs/mdlog.md` に記録してから書く
- 削除は `/.trash/` へ移動 (直接削除しない。中身はcommitしない)
- 人間領域とエージェント領域の分割なし
- 人間からの伝達・ログは `.agents/docs/userlog.md` (エージェントは読取専用)
- 秘密情報は保管庫に置かない (AGENTS.md制約2)
