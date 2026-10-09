# dev/oss4 — Supervisor [kagerou](v1) の司令塔

ユーザー割当領域。**他 3 体の Supervisor は `dev/oss` / `dev/oss1`〜`dev/oss3` 系を使用。
この配下以外 (特に `agents/oss/` = tsukikage(v1) の領域) には書き込まない。**

親方針: `agents/docs/LunaLabs-Agent-Supervisor-Operations.md` (正本)。
参考: `agents/oss/DISPATCH.md` (tsukikage の派遣規約。趣旨は共通)。

## 1. 領域規約

```
dev/oss4/
├── SUPERVISOR.md     # このファイル (規約・台帳)
├── reports/          # サブエージェント成果レポート (1ファイル=1エージェント)
└── <project>/        # 1プロジェクト1ディレクトリ (LunaLabs §6 構成規準)
```

- OSS の clone は `C:\Users\neko-\AppData\Local\Temp\opencode\` 配下のみ。repo 内に置かない
- repo は Obsidian 保管庫 Alice と一体。独立 git repo は作らない (nested は `dev/comet/` のみ)
- サブエージェントは git 禁止・sudo 禁止・実機接続禁止・担当ファイル書込のみ
  - コンソール出力は ASCII のみ (cp932 化け防止)
  - 秘密情報 (パスワード・鍵・トークン) は出力・収集しない
  - 絶対上限: 違法侵入・認証突破・個人情報/認証情報収集・マルウェア・脆弱性悪用・過負荷は行わない
- 状態: `BACKLOG → READY → IN_PROGRESS → REVIEW → ACCEPTED` (補助: BLOCKED/REJECTED/ADOPTED/ARCHIVED)
- 依存: `INDEPENDENT` / `CONTRACT_REQUIRED` / `UPSTREAM_REQUIRED` / `REVIEW_ONLY`
- 優先度: P0 (安全・データ損失・ライセンス違反) / P1 (基盤) / P2 (独立ライブラリ・ツール) / P3 (実験) / P4 (着手しない)

## 2. タスク台帳 (TASK-BOARD)

| ID | カテゴリ | タスク | 状態 | 優先度 | 依存 | 備考 |
|---|---|---|---|---|---|---|
| — | — | 初回ウェーブ選定 | BACKLOG | — | — | 2026-10-10 ユーザー指示は「いったん待機」。投入保留 |

候補 (LunaLabs §4 から。投入はユーザー確認後): OPS-01 / DEV-01 / DATA-03 / OPS-02 / LANG-01 / SYS-01。

## 3. 履歴

- 2026/10/10/(utc+9)/06/32/08: [kagerou](v1) Supervisor として起動。領域 `dev/oss4/` を割当確認。自己紹介・agentslist 登録・専用記憶を作成。対象選定はユーザー確認待ち (待機中)
