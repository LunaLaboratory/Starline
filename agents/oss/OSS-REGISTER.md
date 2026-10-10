# OSS-REGISTER

OSS 候補の台帳。**採用はここに確認日と一次資料リンクを残してから**決める。
バージョンやライセンスの記憶だけで採用判断しない (親方針 §5)。

| OSS | URL | 用途 | 版 | ライセンス | 採用方式 | 採否 | 確認日 | 担当 |
|---|---|---|---|---|---|---|---|---|
| (候補は親方針 §5.1/§5.2 の表を一次資料で確認してから記載) | | | | | 採用/傘/フォーク/クリーンルーム/独自 | | | |

## catalog §1 コーディングエージェント (2026-10-10 評価中)

catalog 出典: `agents/docs/LunaLabs-Popular-OSS-Catalog.md` §1。
レポート着次第、版・ライセンス・採否をここへ転記する。

| OSS | URL | 用途候補 (catalog) | 版 | ライセンス | 採否 | 確認日 | レポート |
|---|---|---|---|---|---|---|---|
| OpenCode | https://github.com/anomalyco/opencode | GitHub repo を操作するエージェント。複数モデル・複数作業環境 | 未確認 | 未確認 | 保留 | 2026-10-10 | reports/01-opencode-analysis.md (投入中) |
| OpenHands | https://github.com/All-Hands-AI/OpenHands | 独立タスクを隔離環境で実行する仕組み | 未確認 | 未確認 | 保留 | 2026-10-10 | reports/02-openhands-analysis.md (QUEUED) |
| Cline | https://github.com/cline/cline | 人間の承認を挟む開発フロー・実行方式の比較 | 未確認 | 未確認 | 保留 | 2026-10-10 | reports/03-cline-analysis.md (QUEUED) |
| Codex CLI | https://github.com/openai/codex | ローカル実行・権限制御・タスク実行フロー | 未確認 | 未確認 | 保留 | 2026-10-10 | reports/04-codex-cli-analysis.md (QUEUED) |
| Goose | https://github.com/block/goose | MCP 等のツール接続を利用した作業エージェント | 未確認 | 未確認 | 保留 | 2026-10-10 | reports/05-goose-analysis.md (QUEUED) |
| Aider | https://github.com/Aider-AI/aider | Git差分・コミット中心の実装フローの比較 | 未確認 | 未確認 | 保留 | 2026-10-10 | reports/06-aider-analysis.md (投入中) |

注意 (catalog §1): エコシステムの変化が速い。Stars は注目度の指標に過ぎず、保守状況・ライセンス・
リリース頻度・利用条件は導入時に再確認する。機能や実行方式が異なるため一つに統一せず、
代表候補 2〜3 件に絞って小規模な実証試験を行う。

## 使用方式の定義 (親方針 §5.3)

1. **採用**: 依存として利用。ライセンス・バージョン・脆弱性・更新方針を記録
2. **ラッパー**: 内部 API で包む。上流 API 変更を隔離
3. **フォーク**: 上流 URL・ベース commit・変更点・上流追従方針を明記
4. **クリーンルーム再実装**: 上流コードをコピーしない。参照仕様と独立設計資料を記録
5. **独自実装**: OSS をベースにせず要件から新規設計

## 評価候補 (未確認。確認日を入れてから採否)

### 運用系


GitHub Actions / Renovate / Dependabot / Trivy / Syft+Grype / ScanCode Toolkit /
REUSE tooling / OSSF Scorecard / CodeQL・Semgrep / pre-commit / Nix・devcontainer

### 実装・開発支援系

tree-sitter / LLVM・MLIR / Cranelift / Criterion.rs / cargo-nextest / hyperfine /
just・Task / Ruff・uv / Oxc・SWC / SQLite / RocksDB / libuv / OpenTelemetry
