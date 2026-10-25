# ADR 0001 — 成果物は `projects/software/oss/` 配下・nested repo は作らない

- 日付: 2026-10-10
- 状態: 採択
- 担当: Supervisor [tsukikage](list/tsukikage.md)

## 文脈

親方針 §6 は独立した成果物を独立リポジトリにすることを求めている。
一方この repo は Obsidian 保管庫 Alice と一体であり、AGENTS.md は
「保管庫 = リポジトリルート」と定めている。既存の nested repo は `projects/software/comet/` のみ。

## 決定

1. 成果物は `projects/software/oss/<project>/` に置く (ユーザー確定 2026-10-10)
2. nested git repo は作らない。履歴は親 repo の commit で管理する
3. PR 運用 (main 直接 push 禁止) は branch + commit + Supervisor の受け入れ判定で代替する

## 理由

- 保管庫と repo が一体のため、repo を増やすと Obsidian の索引が壊れる
- `gh` CLI がなく push 認証情報も保存しない方針なので、PR 自動化ができない
- parent repo の commit 履歴で十分な追跡ができる

## 影響

- 外部公開が必要になった場合だけ、その時点で独立 repo へ切り出す (別 ADR)
- CI は親 repo の GitHub Actions を使うか、ローカル検証で代替する

## 検討した代替案

- `projects/software/oss/<project>/` をそれぞれ nested repo にする → `projects/software/comet/` の前例はあるが
  保管庫の索引・AGENTS.md の追跡対象外ルールと衝突するため見送り
