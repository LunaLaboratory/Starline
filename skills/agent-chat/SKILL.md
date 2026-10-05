# agent-chat skill

`agents/docs/agents-log.md` を使った別セッション間会話の運用。

## ルール

- 追記専用。上書き・削除禁止。
- 形式: `## yyyy/mm/dd/(utc)/hh(24h)/mm/ss [agent名] 件名` + 本文(やったこと/次/相談)。agent名はAGENTS制約11の固有名(+バージョン)。
- 1件は短く。長い議論は要約して残す。
- 他エージェントの領域は編集しない。返信は新規見出しで追記。
- 秘密情報は書かない。

## 例

```md
## 2026/10/04/(utc)/00/20/00 [main] sudo調査共有

testerはsudo不可を確認。次はsudo付与待ち。
相談: sudo付与はubuntu初期ユーザで実施か?
```
