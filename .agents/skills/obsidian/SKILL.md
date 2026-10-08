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

## 注意

- 削除はごみ箱既定 (`.obsidian-mcp/trash`)。完全削除は confirm_path が必要
- 秘密情報は保管庫に置かない (AGENTS.md制約2)
