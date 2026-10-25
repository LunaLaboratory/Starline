# LunaLabs向け 人気OSS候補一覧

**目的:** LunaLabs の大量並列コーディングエージェント運用で、採用・評価する価値がある知名度の高い OSS を把握する。  
**方針:** 独自実装のアイデア一覧ではなく、既存の OSS プロジェクトのみを掲載する。人気度は注目度・利用実績の目安であり、品質や採用適性を保証するものではない。  
**確認日:** 2026-10-10

## 1. コーディングエージェント

| OSS | 主な用途 | LunaLabsでの用途候補 | リンク |
|---|---|---|---|
| OpenCode | モデルを選択できるターミナル中心のコーディングエージェント | GitHubリポジトリを操作するエージェント候補。複数モデル・複数作業環境の評価 | https://github.com/anomalyco/opencode |
| OpenHands | 自律型ソフトウェア開発エージェントと実行基盤 | 独立タスクを隔離環境で実行する仕組みの評価 | https://github.com/All-Hands-AI/OpenHands |
| Cline | IDE・CLI系のコーディングエージェント | 人間の承認を挟む開発フローやエージェント実行方式の比較 | https://github.com/cline/cline |
| OpenAI Codex CLI | ターミナルでコードを読み、編集し、コマンドを実行するエージェント | ローカル実行、権限制御、タスク実行フローの評価 | https://github.com/openai/codex |
| Goose | 拡張可能なローカルエージェント。ツール連携を重視 | MCP等のツール接続を利用した作業エージェントの評価 | https://github.com/block/goose |
| Aider | Gitリポジトリを中心に編集するターミナル型ペアプログラミングツール | Git差分・コミットを中心とした実装フローの比較 | https://github.com/Aider-AI/aider |

**選び方:** Supervisor が多数のエージェントを一括管理する用途では、個々のコーディング性能だけでなく、ヘッドレス実行、コンテナ・サンドボックス、ログ、キャンセル、モデル選択、GitHub連携、利用料金、権限制御を検証する。これらのプロジェクトは機能や実行方式が異なるため、単純に一つへ統一せず、代表候補を2〜3件に絞って小規模な実証試験を行う。

コーディングエージェントのエコシステムは変化が速い。GitHub Stars は注目度の指標に過ぎず、現在の保守状況、ライセンス、リリース頻度、利用条件を導入時に再確認する。人気度の参考比較: https://agentgid.com/lists/open-source-coding-agents/

## 2. 言語処理・コンパイラ

| OSS | 主な用途 | LunaLabsでの用途候補 | リンク |
|---|---|---|---|
| tree-sitter | 増分構文解析・構文木生成 | Lang の構文ハイライト、エディター連携、構文解析ツール | https://github.com/tree-sitter/tree-sitter |
| LLVM | コンパイラ基盤、最適化、コード生成 | Lang のバックエンド候補の調査 | https://github.com/llvm/llvm-project |
| MLIR | コンパイラ用の多段階中間表現基盤 | 将来的な複数バックエンド・高水準IRの検討 | https://github.com/llvm/llvm-project/tree/main/mlir |
| Cranelift | コード生成基盤 | Lang のコンパイル/JIT方式を比較する候補 | https://github.com/bytecodealliance/wasmtime/tree/main/cranelift |
| SWC | JavaScript/TypeScript向けコンパイラ・ツール群 | LunaLabsのJS/TSランタイム周辺ツールを評価 | https://github.com/swc-project/swc |
| Oxc | JavaScript/TypeScript向け高性能ツール群 | パーサ、リンター、変換処理などの比較 | https://github.com/oxc-project/oxc |

**注意:** これらを Lang の独自言語仕様そのものの代替として扱わない。構文解析、IR、最適化、コード生成、エディター連携など、どの層を利用するかを分けて評価する。

## 3. データベース・ストレージ

| OSS | 主な用途 | LunaLabsでの用途候補 | リンク |
|---|---|---|---|
| PostgreSQL | 高機能なリレーショナルDB | サービスの永続データ、管理系データの比較対象 | https://github.com/postgres/postgres |
| SQLite | 組み込み型リレーショナルDB | 単一ノードのアカウント・チャット・一般データ | https://github.com/sqlite/sqlite |
| RocksDB | 組み込み型の高性能Key-Valueストレージ | ストレージサービスやデータ層の評価 | https://github.com/facebook/rocksdb |
| MinIO | S3互換オブジェクトストレージの実装 | オブジェクトストレージ要件の比較調査 | https://github.com/minio/minio |
| DuckDB | 分析処理に強い組み込み型DB | ベンチマーク結果やログの分析 | https://github.com/duckdb/duckdb |

**注意:** 人気やベンチマーク結果だけで選定しない。ライセンス、配布条件、データ形式の互換性、バックアップ、障害復旧、同時実行、メンテナンス負荷を評価する。Redis など、過去に一般的なOSSとして扱われていたプロジェクトでもライセンスが変更されている場合があるため、現行ライセンスを個別に確認する。

## 4. 開発・テスト基盤

| OSS | 主な用途 | LunaLabsでの用途候補 | リンク |
|---|---|---|---|
| Playwright | ブラウザ自動テスト | Webサービス、認証、フロントエンドのE2E試験 | https://github.com/microsoft/playwright |
| Vitest | JavaScript/TypeScriptテスト | Vite系プロジェクトのユニットテスト | https://github.com/vitest-projects/software/vitest |
| Vite | フロントエンド開発サーバー・ビルド基盤 | Webツールや管理画面のビルド | https://github.com/vitejs/vite |
| React | UIライブラリ | Web管理画面やエージェント運用画面 | https://github.com/facebook/react |
| Next.js | ReactベースのWebフレームワーク | Webサービスのフロントエンド・サーバー機能 | https://github.com/vercel/next.js |
| Tokio | Rustの非同期ランタイム | Rust製サーバー、CLI、並行処理ツール | https://github.com/tokio-rs/tokio |
| Criterion.rs | Rustベンチマーク | コンパイラ・ライブラリの性能比較 | https://github.com/bheisler/criterion.rs |
| Renovate | 依存関係の更新PRを自動生成 | リポジトリ群の依存更新を標準化 | https://github.com/renovatebot/renovate |

## 5. セキュリティ・監視・運用

| OSS | 主な用途 | LunaLabsでの用途候補 | リンク |
|---|---|---|---|
| Trivy | 脆弱性、設定、秘密情報などのスキャン | CIでの依存・コンテナ・設定チェック | https://github.com/aquasecurity/trivy |
| Syft | ソフトウェア部品表（SBOM）の生成 | リリース成果物と依存関係の台帳 | https://github.com/anchore/syft |
| Grype | SBOM等を用いた脆弱性検査 | リリース前の依存脆弱性チェック | https://github.com/anchore/grype |
| Semgrep | 静的解析・セキュリティルール | PRでのコードパターン検査 | https://github.com/semgrep/semgrep |
| OpenTelemetry | ログ・メトリクス・トレースの標準化 | エージェント実行環境とサービスの可観測性 | https://github.com/open-telemetry/opentelemetry |
| Prometheus | メトリクス収集・監視 | エージェント数、キュー、CI、実行時間の監視 | https://github.com/prometheus/prometheus |
| Grafana | 可観測性ダッシュボード | エージェント運用状況の可視化 | https://github.com/grafana/grafana |
| Kubernetes | コンテナオーケストレーション | 将来の分散実行基盤候補。初期段階では過剰か評価 | https://github.com/kubernetes/kubernetes |
| Docker/Moby | コンテナ実行基盤 | エージェントごとの実行環境分離 | https://github.com/moby/moby |
| Nix | 再現可能な開発環境・ビルド | ローカルとCIの環境差を減らす | https://github.com/NixOS/nix |

## 6. 最初に評価すべき優先候補

LunaLabsの「Supervisor 1体 + 10〜30作業エージェント」という目的に照らすと、最初に評価する価値が高い候補は次のとおり。

1. **OpenHands / OpenCode / Codex CLI** — エージェント実行方式と自動化の比較。要件を満たす候補を2〜3件に絞り、同一タスクで評価する。
2. **Docker/Moby** — 各エージェントのファイルシステムやプロセスを隔離する実行環境。
3. **GitHub Actions** — 各リポジトリのビルド、テスト、静的解析を自動実行。
4. **Renovate** — 大量リポジトリの依存更新を継続管理。
5. **Trivy + Syft + Grype** — セキュリティ検査とSBOMの基盤。
6. **OpenTelemetry + Prometheus + Grafana** — エージェントの稼働状況、失敗、実行時間、キュー滞留の可視化。
7. **tree-sitter / LLVM / Cranelift** — Lang関連の言語ツールやバックエンドの研究対象。必要な層だけ採用する。
8. **SQLite / RocksDB / PostgreSQL** — データの種類と運用要件に応じて選ぶ。1つに統一する必要はない。
9. **Playwright / Vitest** — WebサービスとJS/TSツールのテスト基盤。

## 7. Supervisor に課す OSS 採用ルール

- 初期段階で全候補を導入しない。まず候補ごとに用途、ライセンス、保守状況、統合工数、セキュリティ、代替案を確認する。
- 同じ用途の候補を複数の作業エージェントに本格実装させる前に、短い比較タスクで選定する。
- リポジトリの README、ライセンス、公式ドキュメント、リリース履歴を一次資料として確認する。
- 既存OSSの採用、ラッパー、フォーク、独立実装を明確に区別する。
- OSSであることと、無料で無制限に利用できることを混同しない。外部サービスの料金、利用規約、モデルAPI料金も確認する。
- ライセンスはリポジトリ単位だけでなく、依存関係・サブコンポーネント・配布物まで確認する。
- 重要な判断は `OSS-REGISTER.md` に、URL、バージョン、ライセンス、用途、確認日、採否、根拠を記録する。
- 人気度は候補を発見するための指標とし、採用判断はLunaLabsの要件と実測結果に基づいて行う。
