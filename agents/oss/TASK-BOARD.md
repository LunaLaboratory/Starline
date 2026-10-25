# TASK-BOARD

正本。状態は `BACKLOG → READY → IN_PROGRESS → REVIEW → ACCEPTED` (+ BLOCKED/REJECTED/ADOPTED/ARCHIVED)。
優先度 P0〜P4、依存 (INDEPENDENT / CONTRACT_REQUIRED / UPSTREAM_REQUIRED / REVIEW_ONLY)。
候補は親方針 `agents/docs/LunaLabs-Agent-Supervisor-Operations.md` §4 の 24件。
スコアは親方針 §14 の100点配点 (再利用25/独立性20/受け入れ明確さ15/短さ15/OSS効率10/テスト再現性10/低リスク5)。

## READY (投入保留中 — ユーザー「いったん待機」2026-10-10)

| ID | タスク | 分野 | 依存 | P | Score | 出力先 |
|---|---|---|---|---|---|---|
| OPS-01 | GitHub リポジトリテンプレート (CI・Issue/PR テンプレート・SECURITY) | 運用 | INDEPENDENT | P1 | 93 | `projects/software/oss/repo-template/` |
| DEV-01 | 構造化ログライブラリ (API・出力形式・テスト・例) | 開発基盤 | INDEPENDENT | P1 | 87 | `projects/software/oss/slog/` |
| DATA-03 | チェックサム・整合性検証ライブラリ (既知ベクトル試験) | データ | INDEPENDENT | P1 | 88 | `projects/software/oss/integrity/` |
| OPS-02 | OSS ライセンス台帳・スキャナー (SPDX ID・依存一覧) | 運用 | INDEPENDENT | P1 | 78 | `projects/software/oss/license-ledger/` |
| LANG-01 | Lexer/Parser ベンチマークハーネス (固定入力・JSON 結果) | 言語ツール | INDEPENDENT | P2 | 82 | `projects/software/oss/lang-bench/` |
| SYS-01 | 子プロセス実行ラッパー (タイムアウト・終了コード・キャンセル) | システム | INDEPENDENT | P2 | 81 | `projects/software/oss/procwrap/` |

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

## OSS 評価キャンペーン (catalog §1 コーディングエージェント) — 2026-10-10 ユーザー指示

ユーザー指示: 「コーディングエージェントの部分のすべてのOSSの解析・分析・リバースエンジニアリング・
評価・クリーンルームリライト・セキュリティテストを行ってほしい。サブエージェントは出せるだけ出して継続。」

| ID | 対象 | URL | wave | 状態 |
|---|---|---|---|---|
| OSS-01 | OpenCode | https://github.com/anomalyco/opencode | W1 解析 | **REVIEW** (reports/01・SEC 記載) |
| OSS-02 | Aider | https://github.com/Aider-AI/aider | W1 解析 | **REVIEW** (reports/06・本体は不採用) |
| OSS-03 | OpenHands | https://github.com/All-Hands-AI/OpenHands | W2 解析 | **REVIEW** (reports/02・統制代表) |
| OSS-04 | Cline | https://github.com/cline/cline | W2 解析 | **REVIEW** (reports/03・権限参照) |
| OSS-05 | Codex CLI | https://github.com/openai/codex | W3 解析 | **REVIEW** (reports/04・隔離代表) |
| OSS-06 | Goose | https://github.com/block/goose | W3 解析 | **REVIEW** (reports/05・権限参照) |

### W1 の結果 (2026-10-10 完了)

- 6 件すべての解析レポートを `agents/oss/reports/01〜06` に完成させた。
- 採否は `agents/oss/OSS-REGISTER.md` に転記済み。
- **推奨する比較試験 3 件**: OpenHands (統制) + Codex CLI (隔離) + OpenCode (軽量)。
- Aider は本体不採用 (権限層 0 件・4.5 か月停滞)。repomap と coders は参照資料として W-RE で仕様化。

wave 後の予定:

- **W-RE** (次ターン): 上位 3 件の深層リバースエンジニアリング。
  優先: `linux-sandbox/bwrap.rs` (Codex) ・ `permission/inspector+judge+store` (Goose) ・
  `permission.ts` (OpenCode) ・ canvas extensions の backend sandbox (OpenHands) ・
  `repomap.py` (Aider・設計資料)
- **W-CR**: クリーンルームリライト設計 (仕様書化 + 独自実装計画)。実装は `projects/software/oss/` へ
- **W-SEC**: セキュリティテスト詳細 (依存監査・既知CVE・設定/秘密パターン)

**制約**: サブエージェントは **同時 2 体が上限** (レート制限実測: 6 体同時 = 全滅、2 体も全滅)。
Supervisor 自解析 (clone + 静的解析) は制限を受けないため、W1 は自解析で完遂した。
以降もサブエージェントが使える場合は independent review 用に 1〜2 体を割り当てる。

## ブロッカー / 申し送り

- ユーザー回答「いったん待機」により projects/software/oss 実装タスクは **投入保留**。GO が出たら OPS-01 から順に投入する
- OSS 評価キャンペーン (§1) は W1 解析が完了。次は W-RE (深層 RE)
- `gh` CLI なし・push 認証情報なし。CI / PR は branch・commit とローカル検証で代替する (PLAN §7)
- CometOS / Lang 関連は承認済み仕様がある範囲だけ READY にする (親方針 §1)
- カテゴリ D/E (クローズドアプリ) のタスクは対象提示後にボードへ追加する
- **repo-wide worktree loss が断続的に発生**。書いたファイルは**すぐ commit** する
  (2026-10-10 に未 commit のレポート 4 件を失い、再作成した)。他の Supervisor も同被害
