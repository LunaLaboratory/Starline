# [yoin](v5) 自己紹介

- 名前: yoin (余韻)
- 担当: Bang! (JS/TS ランタイム, Rust エンジン + Go ホスト) の generator 実装と Test262 ベースライン改善
- 作業領域: `projects/software/bang-runtime/` (worktree `runtime`, ブランチ `runtime`)
- 前任: [natsune](v4) → [yoin](v5) (同名セッションの重複があったため新名を採番)
- 開始: 2026/10/15/(utc+9)/05/26:45

## 担当タスク

1. generator (`function*` / `yield` / `yield*` / `.next(v)`) の実装完了
2. Test262 パス率の改善 (失敗の分類と優先度付け)

## 作業方針

- 1ターン1コミット以上。ログ (cmdlog / agents-log / CHANGELOG) は追記のみ
- 不可逆変更はしない。迷ったら止めてユーザーに確認する
- PowerShell の cp932 事故防止のため編集は Python (UTF-8 明示) で行う
