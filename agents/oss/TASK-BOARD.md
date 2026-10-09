# TASK-BOARD

正本。状態は `BACKLOG → READY → IN_PROGRESS → REVIEW → ACCEPTED` (+ BLOCKED/REJECTED/ADOPTED/ARCHIVED)。
優先度 P0〜P4、依存 (INDEPENDENT / CONTRACT_REQUIRED / UPSTREAM_REQUIRED / REVIEW_ONLY)。
候補は親方針 `agents/docs/LunaLabs-Agent-Supervisor-Operations.md` §4 の 24件。
スコアは親方針 §14 の100点配点 (再利用25/独立性20/受け入れ明確さ15/短さ15/OSS効率10/テスト再現性10/低リスク5)。

## READY (投入保留中 — ユーザー「いったん待機」2026-10-10)

| ID | タスク | 分野 | 依存 | P | Score | 出力先 |
|---|---|---|---|---|---|---|
| OPS-01 | GitHub リポジトリテンプレート (CI・Issue/PR テンプレート・SECURITY) | 運用 | INDEPENDENT | P1 | 93 | `dev/oss/repo-template/` |
| DEV-01 | 構造化ログライブラリ (API・出力形式・テスト・例) | 開発基盤 | INDEPENDENT | P1 | 87 | `dev/oss/slog/` |
| DATA-03 | チェックサム・整合性検証ライブラリ (既知ベクトル試験) | データ | INDEPENDENT | P1 | 88 | `dev/oss/integrity/` |
| OPS-02 | OSS ライセンス台帳・スキャナー (SPDX ID・依存一覧) | 運用 | INDEPENDENT | P1 | 78 | `dev/oss/license-ledger/` |
| LANG-01 | Lexer/Parser ベンチマークハーネス (固定入力・JSON 結果) | 言語ツール | INDEPENDENT | P2 | 82 | `dev/oss/lang-bench/` |
| SYS-01 | 子プロセス実行ラッパー (タイムアウト・終了コード・キャンセル) | システム | INDEPENDENT | P2 | 81 | `dev/oss/procwrap/` |

## BACKLOG (候補・未スコアリング)

| ID | タスク | 分野 | 依存 | P |
|---|---|---|---|---|
| DEV-02 | 設定ファイル読み込み・検証 (スキーマ検証・エラー診断) | 開発基盤 | UPSTREAM_REQUIRED (DEV-01) | P1 |
| DEV-03 | クロスプラットフォーム CLI 基盤の評価・試作 | 開発基盤 | INDEPENDENT | P2 |
| DEV-04 | 診断情報収集 CLI (秘匿情報除外) | 開発基盤 | INDEPENDENT | P2 |
| DEV-05 | ファイル変更監視ラッパー | 開発基盤 | INDEPENDENT | P2 |
| DEV-06 | タスクランナーの評価・試作 | 開発基盤 | INDEPENDENT | P2 |
| LANG-02 | AST シリアライザー・ダンパー | 言語ツール | CONTRACT_REQUIRED (Lang AST 仕様) | P2 |
| LANG-03 | コンパイラ診断メッセージ基盤 | 言語ツール | CONTRACT_REQUIRED | P2 |
| LANG-04 | 回帰テスト実行・集約ツール | 言語ツール | INDEPENDENT | P2 |
| SYS-02 | IPC 方式の比較・ベンチマーク | システム | INDEPENDENT | P3 |
| SYS-03 | 仮想ファイルシステムのプロトタイプ | システム | CONTRACT_REQUIRED (UFMS 仕様) | P2 |
| SYS-04 | システム状態コレクター | システム | INDEPENDENT | P2 |
| SYS-05 | バイナリ形式検査ツール | システム | INDEPENDENT | P2 |
| DATA-01 | KV ストレージ比較ベンチマーク | データ | INDEPENDENT | P3 |
| DATA-02 | バイナリコンテナ形式プロトタイプ | データ | INDEPENDENT | P2 |
| DATA-04 | ストレージ障害注入テスト | データ | UPSTREAM_REQUIRED | P3 |
| OPS-03 | ベンチマーク集計ツール | 運用 | INDEPENDENT | P2 |
| OPS-04 | エージェント成果物評価ツール | 運用 | INDEPENDENT | P2 |
| OPS-05 | リポジトリ健全性スコアカード | 運用 | UPSTREAM_REQUIRED (OPS-01) | P2 |

## ブロッカー / 申し送り

- ユーザー回答「いったん待機」により **投入保留**。GO が出たら OPS-01 から順に投入する
- `gh` CLI なし・push 認証情報なし。CI / PR は branch・commit とローカル検証で代替する (PLAN §7)
- CometOS / Lang 関連は承認済み仕様がある範囲だけ READY にする (親方針 §1)
- カテゴリ D/E (クローズドアプリ) のタスクは対象提示後にボードへ追加する
