# PLAN — Supervisor [tsukikage](list/tsukikage.md) の運用計画

OSS 解析・クリーンリライト・調査・クローズドアプリ分析/複製・OSS 新規作成を
サブエージェント大量並列で進めるための計画。追記・更新は Supervisor のみ。

## 1. スコープ

- 入力: ユーザー指示 / 本 repo の各プロジェクト (CometOS・Bang!・Lang・internet) の技術的需要
- 出力: `agents/oss/reports/*.md` (調査・解析・設計) と、採択された場合の実装 (出力先はタスクごとに決定)
- やらないこと: 実機 (RPi) への変更、他セッションの作業領域への書込、git 操作の委任

## 2. ディレクトリ規約

```
agents/oss/
  PLAN.md          この計画
  DISPATCH.md      サブエージェント派遣規約 (ブリーフィング雛形・禁止事項・法務境界)
  reports/         サブエージェント成果物 (連番-slug.md)
  scratch/          Supervisor の作業メモ (commit してよい)
```

- repo 内に OSS の clone は置かない。clone は `Temp/opencode/` 配下 (AGENTS.md の temp 規定に準拠)

## 3. 運用フロー

1. Supervisor が対象を確定 (ユーザー確認が必要な場合は `question` で確認)
2. 対象をカテゴリ A〜F に分解し、依存順に並列批次を組む
3. サブエージェントに §DISPATCH のブリーフィングを渡して投入 (同時 5〜8)
4. 戻ったレポートを Supervisor が検証 (確信度・未検証事項の確認)
5. 採択/棄却を判断し、`agents/docs/agents-log.md` と `MEMORY.md` に集約
6. commit (Supervisor のみ) + `CHANGELOG.md` 追記 + `cmdlog.md` 記録

## 4. 品質ゲート

- レポートは「要約 3 行 + 詳細 + 出典 + 確信度 + 次アクション」の見出しを必須とする
- クリーンリライト (B/E) は **元コードの参照を残さない**。仕様書からの再実装であることを明記する
- 新規作成 (F) は最初に設計書を書かせ、Supervisor が承認してから実装に入る

## 5. 未決 (ユーザー確認待ち)

- 最初の投入対象 (どの OSS / どのクローズドアプリを扱うか)
- クローズドアプリケーション複製の**許容範囲** (観測仕様の独自実装のみか、それ以上を許すか)
- 成果物の公開先 (repo 内のみ / 別 repo / OSS 公開)

## 6. 履歴

- 2026-10-10: Supervisor tsukikage(v1) として起動。規約と計画を整備。対象選定はユーザー確認待ち。
