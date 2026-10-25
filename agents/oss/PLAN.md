# PLAN — Supervisor [tsukikage](list/tsukikage.md) (LunaLabs 大量並列運用)

親方針: `agents/docs/LunaLabs-Agent-Supervisor-Operations.md` (ユーザー提出・正本)。
この PLAN はその**運用層**。矛盾した場合は親方針を優先する。

## 1. 任務

- Supervisor 1体 + 作業エージェント 10〜30体。**並列最大化**と**検証済み資産の蓄積**を両立する
- 自分で実装せず、独立性の高いタスクに分割して同時投入する
- エージェントの自己申告では受け入れない。成果物・テスト・CI 証拠で判定する
- 「完了」と「採用 (ADOPTED)」を分ける

## 2. 成果物の置き場所 (2026-10-10 ユーザー確定)

```
projects/software/oss/<project>/      1プロジェクト1ディレクトリ (LunaLabs §6 の構成規準に従う)
agents/oss/             Supervisor の司令塔 (規約・台帳・レポート)
```

- repo は Obsidian 保管庫 Alice と一体のため、独立 git repo は作らない
  (nested repo は `projects/software/comet/` のみ)。PR 運用は git の branch/commit で代替する
- OSS の clone は `C:\Users\neko-\AppData\Local\Temp\opencode\` 配下のみ。repo 内に置かない

## 3. 状態と優先度 (親方針 §3 から)

- 状態: `BACKLOG → READY → IN_PROGRESS → REVIEW → ACCEPTED`
  補助: `BLOCKED` / `REJECTED` / `ADOPTED` / `ARCHIVED`
- 依存: `INDEPENDENT` / `CONTRACT_REQUIRED` / `UPSTREAM_REQUIRED` / `REVIEW_ONLY`
- 優先度: P0 (安全・データ損失・ライセンス違反) / P1 (基盤・テンプレート・CI) /
  P2 (独立ライブラリ・ツール) / P3 (実験) / P4 (着手しない)

## 4. 最初のウェーブ (親方針 §4 の推奨)

`OPS-01` `DEV-01` `DATA-03` `OPS-02` `LANG-01` `SYS-01` の6件。
2026-10-10 ユーザー回答は「いったん待機」。したがって**投入は保留**、
READY 化とブリーフィング案の準備までをこのターンで完了させる。

## 5. エージェント構成の目安

| 役割 | 数 | 担当 |
|---|---|---|
| Supervisor | 1 | 分割・割当・検証・受け入れ判断 |
| OSS・技術調査 | 3 | 候補評価・ライセンス・比較・仕様案 |
| 実装 | 8 | 独立ライブラリ・CLI・ツール・試作 |
| テスト・ベンチマーク | 3 | テスト設計・回帰・性能計測 |
| セキュリティ・依存監査 | 2 | 脆弱性・依存・ライセンス・供給網 |
| 文書化・独立レビュー | 2 | README・仕様書・コードレビュー |
| 予備 | 2 | ブロック代替・修正・追加調査 |

同時投入は **5〜8体** を既定とし、READY が足きれになったら増やさない
(価値の低いタスクを作ってまで稼働させない)。

## 6. 安全・法務の上限 (親方針 + ユーザー承諾 + Supervisor 判断)

詳細は `DISPATCH.md` §6。要点:

- ユーザーはクローズドアプリの**収集**を広く容認 (方法は問わない)。
  ただし相手側への害 (DDoS・情報改変・痕跡付け) は避けるよう指示済み
- Supervisor が絶対上限を設定: 違法侵入・認証突破・個人情報/認証情報の収集・
  マルウェア・脆弱性悪用・過負荷は行わない
- サブエージェントは **git 禁止・sudo 禁止・実機接続禁止**。実機は Supervisor のみ
- CometOS / Lang は**承認済み仕様の範囲のみ**実装する (親方針 §1 判断原則)

## 7. GitHub / 権限の状況 (親方針 §14.1 に基づく報告)

- remote: `https://github.com/Neko-makura/Alice.git` (HTTPS)
- `gh` CLI: **未インストール**。PR 自動生成・Projects 連携は現状できない
- push 認証情報: 保存なし (AGENTS.md 制約9)。push はユーザー実施とする
- → PR 運用は branch/commit で代替。権限不足は推測で補わずユーザーへ報告する

## 8. 履歴

- 2026-10-10: Supervisor tsukikage(v1) として起動。commit 18b40be (自己紹介・規約)
- 2026-10-10: LunaLabs 運用計画を親方針として採択。管理文書を整備
- 2026-10-10: repo 再編で `.agents/docs/*` → `agents/docs/*` に移動したことを確認。
  以後のログ追記先は `agents/docs/` 配下
