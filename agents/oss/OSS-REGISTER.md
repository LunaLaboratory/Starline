# OSS-REGISTER

OSS 候補の台帳。**採用はここに確認日と一次資料リンクを残してから**決める。
バージョンやライセンスの記憶だけで採用判断しない (親方針 §5)。

| OSS | URL | 用途 | 版 | ライセンス | 採用方式 | 採否 | 確認日 | 担当 |
|---|---|---|---|---|---|---|---|---|
| (候補は親方針 §5.1/§5.2 の表を一次資料で確認してから記載) | | | | | 採用/傘/フォーク/クリーンルーム/独自 | | | |

## catalog §1 コーディングエージェント (2026-10-10 評価中)

catalog 出典: `agents/docs/LunaLabs-Popular-OSS-Catalog.md` §1。
版・ライセンス・採否は解析結果 (reports/01〜06) から転記済み。

| OSS | URL | 用途候補 (catalog) | 版 | ライセンス | 採否 | 確認日 | レポート |
|---|---|---|---|---|---|---|---|
| OpenCode | https://github.com/anomalyco/opencode | GitHub repo を操作するエージェント。複数モデル・複数作業環境 | 055d95b | MIT | 比較試験候補 (2位・軽量代表) | 2026-10-10 | reports/01-opencode-analysis.md |
| OpenHands | https://github.com/All-Hands-AI/OpenHands | 独立タスクを隔離環境で実行する仕組み | e0a26af | MIT | **比較試験の最優先 (1位・統制代表)** | 2026-10-10 | reports/02-openhands-analysis.md |
| Cline | https://github.com/cline/cline | 人間の承認を挟む開発フロー・実行方式の比較 | bf71bf7 | Apache-2.0 | 権限設計の参照 (クリーンルーム素材) | 2026-10-10 | reports/03-cline-analysis.md |
| Codex CLI | https://github.com/openai/codex | ローカル実行・権限制御・タスク実行フロー | 806d973 | Apache-2.0 | **比較試験候補 (1位タイ・隔離代表)** | 2026-10-10 | reports/04-codex-cli-analysis.md |
| Goose | https://github.com/block/goose | MCP 等のツール接続を利用した作業エージェント | 3bd8520 | Apache-2.0 | 権限層設計の参照 (inspector/judge/store) | 2026-10-10 | reports/05-goose-analysis.md |
| Aider | https://github.com/Aider-AI/aider | Git差分・コミット中心の実装フローの比較 | 5dc9490 | Apache-2.0 | **不採用 (本体)**。repomap・編集戦略は参照資料 | 2026-10-10 | reports/06-aider-analysis.md |

### Wave 1 解析の結論 (Supervisor 判断)

1. **目的が最も近いのは OpenHands** ("Agent Canvas"。ACP 互応エージェントを local/remote/cloud 横断で
   統制。beta)。LunaLabs の Supervisor 構成と設計思想が一致する。
2. **隔離と権限が最も重厚なのは Codex CLI** (Linux bubblewrap / macOS seatbelt /
   Windows sandbox の 3 OS ネイティブ実装 + `permissions.rs` 184KB + guardian 概念)。Rust 118 クレート。
3. **権限設計の参照実装は Cline と Goose**。Cline は command-guard・subprocess-sandbox・
   plugin-sandbox・approval。Goose は permission の inspector/judge/store 分割。
4. **Aider は本体として不採用**。サンドボックス・権限層が 0 件、最終 commit 2026-05-22 で停滞。
   ただし repo map (`repomap.py`) と 14 種類の編集戦略 (`coders/`) は Lang/Bang! の優れた設計資料。
5. catalog の勧めどおり **2〜3 件に絞って同一タスクの比較試験**を行う。
   推奨: **OpenHands + Codex CLI + OpenCode** (統制・隔離・軽量の代表)。
6. **6 件共通の弱点**: 「ログ」と「キャンセル」の専門モジュールが名前から確認できない。
   LunaLabs では 10〜30 体の並列監視に必需なので、比較試験の必須評価軸にする。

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
