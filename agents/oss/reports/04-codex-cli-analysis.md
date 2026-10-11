# 04-codex-cli

- カテゴリ: A (解析) + C (評価) + セキュリティポストチャー
- 対象: OpenAI Codex CLI — https://github.com/openai/codex
- 版・commit: `806d973` (shallow clone、最終 commit 日 2026-10-10)
- 確認日: 2026/10/10
- 実行者: tsukikage (Supervisor が自解析)

## 要約 (3行以内)

Rust ワークスペース (`codex-rs/` に **118 クレート**、.rs 5,232 ファイル) と
TypeScript/Node ラッパー (`codex-cli/`) からなる。**サンドボックスと権限の実装が
6 候補中で最も重厚** (linux-sandbox の bwrap.rs が 125KB、protocol/permissions.rs が 184KB)。
MCP は Rust クライアント (`rmcp-client`, 63 ファイル) を自前実装。Apache-2.0。

## アーキテクチャ (層・モジュール・エントリポイント)

`codex-rs/` の主なクレート (ファイル数の多い順に抜粋):

| クレート | 役割 | 規模 |
|---|---|---|
| `app-server-protocol` | v2 プロトコル (TS スキーマ同梱) | schema/typescript/v2 652・src 45 |
| `app-server` | サーバー本体 | src 87・tests/suite/v2 165 |
| `exec-server` | 実行サーバー | src 82 |
| `windows-sandbox-rs` | Windows サンドボックス | src 73 |
| `rmcp-client` | **Rust MCP クライアント** | src 63 |
| `core` | 中核 (session 58・tools/handlers 53・agent/control 26) | — |
| `linux-sandbox` | **bubblewrap サンドボックス** (bwrap.rs 125KB) | — |
| `codex-mcp` | MCP サーバー/連携 | src 40 |
| `tools`, `http-client`, `cli`, `tui`, `login` (auth 29) | 周辺 | — |
| `sandboxing` | **seatbelt (macOS) とポリシー変換** | src 27 |
| `core/src/tools/network_approval.rs` | ネットワーク承認 | 49KB |
| `apply-patch` | patch 適用・`arg0`・`attachment-store`・`analytics`・`aws-auth`・`chatgpt`・`backend-client` | 小 |
| `agent-identity`・`agent-roles`・`agent-graph-store`・`agent-message-board-client` | マルチエージェント要素 | 小 |

`codex-cli/` は npm 配布用の薄いラッパー (bin + scripts)。

## 制御フロー

`cli/src` が入口、`core/src/session` がセッション、`core/src/tools/handlers` がツール実行、
`app-server` + `app-server-protocol` が外部とのプロトコル境界。
`core/src/exec_policy` と `protocol/src/permissions.rs` が実行ポリシーを定義し、
`network_approval.rs` が個別の承認要求を行う。

## 拡張点 (プラグイン・ツール・MCP)

- `rmcp-client` (63) + `codex-mcp` (40) → MCP は自前 Rust 実装
- `core/src/tools` (37) と `tools/src` (37) → ツール層
- `apply-patch` → ファイル変更の方式
- `external-agent-migration` (27) → 外部エージェントからの移行
- プロトコル v2 に TS スキーマ (652 ファイル) を同梱し、**外部ツールからの統合を想定**

## ランタイム要件 (言語・依存・LLMプロバイダ・認証の扱い)

Rust (stable) + Node/npm ラッパー。Bazel と Cargo の両方でビルド可能
(`BUILD.bazel`, `MODULE.bazel`, `justfile`, `flake.nix`)。
認証は `login/src/auth`、`aws-auth`、`chatgpt` (backend 連携)、`backend-client`。
ChatGPT アカウントまたは API キーが必要と推定されるが**未検証**。

## サンドボックス・権限・ログ・キャンセル

- **Linux**: `linux-sandbox` (bwrap.rs 125KB、tests/suite/sandbox.rs 55KB) → bubblewrap
- **macOS**: `sandboxing` (seatbelt_tests.rs 119KB、policy_transforms_tests.rs 50KB) → sandbox-exec
- **Windows**: `windows-sandbox-rs` (73 ファイル、tests 58KB)
- **権限**: `protocol/src/permissions.rs` 184KB、`core/tests/suite/approvals.rs` 180KB、
  `network_approval.rs` 147KB、`tui/.../approval_overlay.rs` 99KB
- **guardian**: `app-server/tests/suite/v2/guardian_v2.rs` 122KB・guardian_review・
  guardian_subagent_authorization・guardian_retained_context → **人間/別主体による監督の概念**あり
- ログ・キャンセルのモジュール名は未確認 (`exec-server` が担うと推定)

## ライセンス (種別・表示義務・サブコンポーネントの注意)

Apache License 2.0 + `NOTICE` 同梱 (Apache の帰属要件を満たす構成)。
派生物可。変更ファイルの明示が必要。npm ラッパー側 (`codex-cli`) の依存も要確認。
**注意 (独立レビュー R5 で追加)**: `third_party/voice/licenses/LGPL-2.1.txt` が存在する。
音声 (GStreamer/GLib 系) のサブコンポーネントに **LGPL-2.1** が含まれ、ルート NOTICE には未記載。
音声機能を同梱する場合は LGPL の義務 (再配布時のソース提供等) が発生する。未使用なら同梱しない。

## 保守状況 (最終リリース・commit 頻度・contributor 数・issue 対応)

- 最終 commit 日 **2026-10-10** (clone 当日) → 極めて活発
- CI: bazel・cargo-deny (ライセンス/脆弱性検査)・codespell・cla・blocking-ci と厳格
- `CHANGELOG.md`・`SECURITY.md` 同梱
- テスト資産が異常に大きい (guardian 系だけで 300KB 超) → 品質投資が厚い

## セキュリティ評価 (既知CVE/advisory・依存の重大度・秘密情報の扱い・攻撃面・証拠)

- `cargo-deny.yml` を CI に持ち、**依存のライセンスと脆弱性を機械的に検査**している
- 3 OS それぞれに OS ネイティブのサンドボックス実装がある
- guardian (監督) と network approval により、**ネットワーク到達も承認対象**
- 攻撃面: CLI・app-server (プロトコル)・MCP クライアント・npm ラッパー
- **既知 CVE/advisory の確認は未実施**
- 依存の重大度監査は未実施 (ただし cargo-deny の存在は良い兆候)

## LunaLabs 要件との対照

| 評価軸 | 所見 | 証拠 |
|---|---|---|
| ヘッドレス実行 | CLI + app-server (プロトコル v2) | codex-rs/app-server |
| コンテナ・サンドボックス隔離 | **3 OS ネイティブ隔離 (bwrap/seatbelt/windows-sandbox)** | linux-sandbox, sandboxing, windows-sandbox-rs |
| ログ | 未確認 | — |
| キャンセル | 未確認 | — |
| モデル選択 | **マルチプロバイダ** (ollama/lmstudio 等を含む) | codex-rs/config/src/config_toml.rs, cli/src/doctor.rs |
| GitHub 連携 | 未確認 | — |
| 利用料金 | OSS は無料。ChatGPT/API は課金 | 未検証 |
| 権限制御 | **最も重厚** (permissions.rs + approvals + guardian) | 上記 |

## リスクと前提

- OpenAI の ChatGPT/backend 連携 (`chatgpt`・`backend-client`・`aws-auth`) が前提で、
  **LunaLabs の「外部システム利用可」方針と親和するが、外部依存が増える**
- Rust 118 クレートは LunaLabs の Rust 投資と合致するが、理解・追従コストが大きい
- Bazel/npm/pnpm が混在し、ビルド体系が複雑

## 推奨 (採用/ラッパー/フォーク/クリーンルーム/独自) と理由

**隔離と権限の設計を仕様化して取材する最重要候補**。
LunaLabs は「作業エージェントを安全に並列稼働させる」ことが核心なので、
Linux bubblewrap・macOS seatbelt・Windows sandbox・承認プロトコル・guardian の
設計はそのまま参考になる。ただし実装が巨大で fork は重い。
→ **ClaudeCodex として全面導入するより、`linux-sandbox`・`sandboxing`・
承認プロトコルの仕様を抽出して独自実装 (クリーンルーム) する**のが現実的。
OpenHands / OpenCode との 3 件比較試験にも必ず含める。

## 出典

- clone: `C:\Users\neko-\AppData\Local\Temp\opencode\codex` (commit 806d973)
- `README.md`, `LICENSE`, `NOTICE`, `codex-rs/`, `.github/workflows/cargo-deny.yml`
- `codex-rs/linux-sandbox/src/bwrap.rs`, `codex-rs/sandboxing/`,
  `codex-rs/protocol/src/permissions.rs`, `codex-rs/rmcp-client/`

## 確信度 (high/medium/low) と未検証事項

- high: Rust ワークスペースの巨大さ・3 OS サンドボックスの存在・承認/guardian の存在・cargo-deny・活発な保守
- low: ヘッドレス運用・ログ・キャンセル・GitHub 連携・課金・既定の権限ポリシー
- 未検証: 依存の重大度、既知 CVE、ビルド・実行、guardian の正確な意味

## 次アクション

1. `linux-sandbox/src/bwrap.rs` と `sandboxing/` を精読し、**隔離ポリシーを仕様化**する (最優先)
2. `protocol/src/permissions.rs` の権限種別と既定値を書き出す
3. guardian (監督) の役割を確認する — LunaLabs の Supervisor 概念の参照になる可能性
4. 3 件比較試験 (OpenHands / OpenCode / Codex CLI) の同一タスクを設計する
