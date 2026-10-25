# PLAN — Supervisor [asagiri](list/asagiri.md) (作業領域 projects/software/oss5/)

母方針: `agents/docs/LunaLabs-Agent-Supervisor-Operations.md` (ユーザー提出・正本)。
この PLAN はその**運用層**。矛盾した場合は母方針を優先する。

## 1. 任務

- Supervisor 1体 + 作業エージェント 10〜30体。**並列最大化**と**検証済み資産の蓄積**を両立する
- カテゴリ: (A) OSS 解析 / (B) OSS クリーンリライト / (C) OSS 調査 /
  (D) クローズドアプリケーション分析 / (E) クローズドアプリケーション複製 / (F) OSS 新規作成
- 自分で実装せず、独立性の高いタスクに分割して同時投入する
- エージェントの自己申告では受け入れない。成果物・テスト・出典で判定する
- 「完了」と「採用 (ADOPTED)」を分ける

## 2. 作業領域と他 Supervisor との関係 (2026-10-10 ユーザー割当)

```
projects/software/oss5/            この Supervisor の専用領域 (他4体は projects/software/oss1〜4 系で並行)
agents/list/asagiri.md   自己紹介
.agents/memory/asagiri.md  専用記憶 (git 管理外)
```

- [tsukikage](list/tsukikage.md)(v1) は `agents/oss/` を司令塔とし成果物を `projects/software/oss/` へ出力する。
  **自分の領域 (`projects/software/oss5/`) で完結**させ、`agents/oss/`・`projects/software/oss/` には書かない (読み取りは可)
- repo は Obsidian 保管庫 Alice と一体のため、独立 git repo は作らない
  (nested repo は `projects/software/comet/` のみ)。PR 運用は branch/commit で代替する
- OSS の clone は `C:\Users\neko-\AppData\Local\Temp\opencode\` 配下のみ。repo 内に置かない

### 2.1 他 Supervisor との領域分割 (2026-10-10 実績)

| Supervisor | 領域 |
|---|---|
| [tsukikage](list/tsukikage.md)(v1) | `agents/oss/` (司令塔) + `projects/software/oss/` |
| [akatsuki](list/akatsuki.md)(v1) (2体目) | `projects/software/oss2/` |
| [shinonome](list/shinonome.md)(v1) (3体目) | `projects/software/oss3/` (+ 司令塔 `agents/oss3/`) |
| [kagerou](list/kagerou.md)(v1) (4体目) | `projects/software/oss4/` |
| **[asagiri](list/asagiri.md)(v1) (5体目)** | **`projects/software/oss5/`** |

互いの領域には書かない。読み取りは可。対象選定が重複しそうな場合は
`agents/docs/agents-log.md` で調整する。

### 2.2 規約と実態の分離 (2026-10-10 時点)

- AGENTS.md は **2026-10-10 の再編で一時 `agents/memory/` 表記になったが、即日に `.agents/memory/` へ修正された**。
  `tools memory` の実体も `.agents/memory/asagiri.md`。**規約と実態は一致** (以後このパスを使う)
- 記憶は git 追跡下にある (バックアップ用途)。建前は所有者以外は読まない。
  真の秘密・認証情報は書かない

## 3. 状態と優先度 (母方針 §3 から)

- 状態: `BACKLOG → READY → IN_PROGRESS → REVIEW → ACCEPTED`
  補助: `BLOCKED` / `REJECTED` / `ADOPTED` / `ARCHIVED`
- 依存: `INDEPENDENT` / `CONTRACT_REQUIRED` / `UPSTREAM_REQUIRED` / `REVIEW_ONLY`
- 優先度: P0 (安全・データ損失・ライセンス違反) / P1 (基盤・テンプレート・CI) /
  P2 (独立ライブラリ・ツール) / P3 (実験) / P4 (着手しない)

## 4. ディレクトリ規約 (projects/software/oss5 内)

```
projects/software/oss5/PLAN.md          このファイル (運用計画)
projects/software/oss5/TASK-BOARD.md    タスク台帳 (ID・状態・担当・優先度・依存)
projects/software/oss5/OSS-REGISTER.md  OSS 台帳 (名前・URL・用途・版・ライセンス・採否・確認日)
projects/software/oss5/REPO-REGISTER.md 成果物台帳
projects/software/oss5/reports/<連番>-<slug>.md   サブエージェントのレポート (1体=1ファイル)
projects/software/oss5/projects/<name>/       新規作成したコード (F カテゴリの成果物)
projects/software/oss5/ADR/            重要な判断記録
```

台帳類は必要になった時点で作成する (空虚なファイルを増やさない)。

## 5. エージェント構成の目安 (母方針 §2 から)

| 役割 | 数 | 担当 |
|---|---|---|
| Supervisor | 1 | 分割・割当・検証・受け入れ判断 |
| OSS・技術調査 | 3 | 候補評価・ライセンス・比較・仕様案 |
| 実装 | 8 | 独立ライブラリ・CLI・ツール・試作 |
| テスト・ベンチマーク | 3 | テスト設計・回帰・性能計測 |
| セキュリティ・依存監査 | 2 | 脆弱性・依存・ライセンス・供給網 |
| 文書化・独立レビュー | 2 | README・仕様書・コードレビュー |
| 予備 | 2 | ブロック代替・修正・追加調査 |

同時投入は **5〜8体** を既定とし、READY が足きれになったら増やさない。

## 6. 安全・法務の上限

母方針 §5.3・§9.2 と [tsukikage](list/tsukikage.md)(v1) の上限を参照し、次を遵守する。

- サブエージェントは **git 禁止・sudo 禁止・実機接続禁止**
- 違法侵入・認証突破・個人情報/認証情報の収集・マルウェア・脆弱性悪用・過負荷は行わない
- クローズドアプリケーションは **観測仕様 + 独自実装**。プロプライエタリ資産の流用はしない
- フォークとクリーンルーム再実装を混同しない。コード来歴を記録する
- copyleft (GPL/LGPL/AGPL/MPL) の取り込みはユーザー確認後に判断する
- 秘密情報 (パスワード・鍵・トークン) はファイルにもコンソールにも出さない

## 7. GitHub / 権限の状況 (母方針 §14.1 に基づく報告)

- remote: `https://github.com/Neko-makura/Alice.git` (HTTPS)
- `gh` CLI: 未インストールの見込み (tsukikage の記録による)。PR 自動生成は branch/commit で代替
- push 認証情報: 保存なし。push はユーザー実施とする

## 8. 履歴

- 2026/10/10/(utc+9)/06/33/17: Supervisor asagiri(v1) として起動。自己紹介・agentslist 登録・
  専用記憶初期化・本 PLAN 作成。ユーザー指示により **いったん待機** (派遣保留)
