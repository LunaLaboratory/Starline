# 05-goose

- カテゴリ: A (解析) + C (評価) + セキュリティポストチャー
- 対象: Goose — **https://github.com/aaif-goose/goose** (catalog 記載の block/goose は AAIF 移行済み)
- 版・commit: `3bd8520` (shallow clone、最終 commit 日 2026-10-09)
- 確認日: 2026/10/10
- 実行者: tsukikage (Supervisor が自解析)

## 要約 (3行以内)

Rust ワークスペース (`crates/` 15 クレート) + TypeScript デスクトップ UI の構成。
**MCP を第一級の拡張機構** (`goose-mcp`) として持ち、**permission 層が専用モジュール**
(`crates/goose/src/permission/` に inspector・judge・store) として分離されている。
Apache-2.0。Linux Foundation (AAIF) ガバナンスへ移行済み。

## アーキテクチャ (層・モジュール・エントリポイント)

`crates/`:

| クレート | 役割 |
|---|---|
| `goose` | 本体 (`src/acp/server` 27・`src/agents/state_machine` 26・`src/security` 7・`src/permission`・`src/session`・`src/execution`・`src/agents/platform_extensions`) |
| `goose-agent` | エージェントコア (src 6・tests) |
| `goose-cli` | CLI (`src/session` 10・`src/commands` 16・`src/recipes`) |
| `goose-mcp` | **MCP 連携** (`computercontroller` 他) |
| `goose-providers` / `goose-provider-types` | プロバイダ抽象 |
| `goose-local-inference` | ローカル推論 |
| `goose-context-management` | コンテキスト管理 |
| `goose-sdk` / `goose-sdk-types` | SDK |
| `goose-acp-macros` | ACP マクロ |
| `goose-roaming` | 未調査 |
| `goose-test` / `goose-test-support` | テスト基盤 |

UI は `ui/desktop` (TypeScript、settings/permission コンポーネント群)。

## 制御フロー

`goose/src/agents/state_machine` (26 ファイル) が中心。ツール承認は
`state_machine/ops_tool_approval.rs` (10KB) として状態機械の一部。
`src/session`・`src/execution`・`extension_manager` が実行を構成。
`goose/src/acp/server` (27) が ACP サーバーとして外部 (IDE 等) から操作される入口。

## 拡張点 (プラグイン・ツール・MCP)

- **MCP が主拡張機構** (`goose-mcp` クレート)
- `agents/platform_extensions/` (10 ファイル) → プラットフォーム別拡張
  (`developer` 6・`analyze` 5 のサブモジュール)
- `cli/src/recipes` (6) → 定型ワークフロー (recipe)
- ドキュメント: `documentation/docs/guides/managing-tools/tool-permissions.md`・
  `goose-permissions.md`・`mcp/container-use-mcp.md` (コンテナ利用の MCP まで整備)

## ランタイム要件 (言語・依存・LLMプロバイダ・認証の扱い)

Rust (`Cargo.lock` 376KB) + Node/TS デスクトップ UI。`Justfile`・`Dockerfile`・
`download_cli.ps1/sh` → Windows でも配布。`deny.toml` (cargo-deny) と `clippy.toml` あり。
`goose-local-inference` により**ローカルモデル**も視野に入る。
**未検証**: 必要キー・課金。

## サンドボックス・権限・ログ・キャンセル

- `crates/goose/src/permission/`:
  - `permission_inspector.rs` (16.5KB)
  - `permission_judge.rs` (10.8KB)
  - `permission_store.rs` (4.8KB)
  - `config/permission.rs` (22.7KB)
  - `tests/permission_persistence.rs` (5KB)
  → **権限の「検査・判定・永続化」が明確に分離**された設計
- UI: `PermissionModal.tsx`・`PermissionSetting.tsx`・`PermissionRulesModal.tsx`・
  `ToolApprovalButtons.tsx`・`acp/permissionRequests.test.ts` → ルールベース権限と承認 UI
- **隔離: 実装なし**。`documentation/docs/mcp/container-use-mcp.md` は外部 MCP サーバー
  (container-use.com) を goose extension として追加する**導入手順書**であり、
  goose 自身に隔離実装はない (独立レビュー R6 で訂正)。
  OS ネイティブ隔離 (bwrap/seccomp/landlock) の専門クレートも名前からは検出されない。
  ブログ "isolated development environments" (2025-06-19) は同梱されているが実装の証拠ではない
- OS ネイティブ隔離 (bwrap/seccomp) の専門クレートは名前からは検出されない
- ログ: `documentation/docs/guides/logs.md` が存在 (設定手順書)。
  キャンセル機能はこの探索では `cancellation` 系を発見できず**未確認**
  (独立レビューの `cancellation.rs` 指摘は当方の再探索では再現せず)

## ライセンス (種別・表示義務・サブコンポーネントの注意)

Apache License 2.0 (`opensource.org/licenses/Apache-2.0` バッジ)。
派生物可。変更の明示と NOTICE 保持が必要。`deny.toml` で依存ライセンスを機械管理。

## 保守状況 (最終リリース・commit 頻度・contributor 数・issue 対応)

- 最終 commit 日 2026-10-09 → 活発
- CI: build-cli (linux/mac/windows)・bundle 系・canary・cargo-deny・
  **cargo-machete** (未使用依存検出) と多系統
- `GOVERNANCE.md`・`MAINTAINERS.md`・`RELEASE.md`・`RELEASE_CHECKLIST.md`・
  `MERGE_FIXES.md`・`I18N.md`・`CUSTOM_DISTROS.md` → ガバナンスの成熟度が高い
- Linux Foundation (AAIF) バッジ

## セキュリティ評価 (既知CVE/advisory・依存の重大度・秘密情報の扱い・攻撃面・証拠)

- `SECURITY.md`・`CODE_OF_CONDUCT.md` あり
- cargo-deny + cargo-machete で依存のライセンス・脆弱性・未使用依存を CI 管理
- 権限がスタンドアロンの層 (inspector/judge/store) として実装され、テストも持つ
- ブログ「agentic guardrails」が同梱 → 防御設計の思想が明示されている
- 攻撃面: CLI・ACP サーバー・MCP・デスクトップ UI
- **既知 CVE/advisory の確認は未実施**。依存の重大度監査は未実施

## LunaLabs 要件との対照

| 評価軸 | 所見 | 証拠 |
|---|---|---|
| ヘッドレス実行 | CLI + ACP サーバー | crates/goose/src/acp/server |
| コンテナ・サンドボックス隔離 | **なし** (外部 MCP の導入手順書のみ) | documentation/docs/mcp/container-use-mcp.md |
| ログ | 未確認 | — |
| キャンセル | 未確認 | — |
| モデル選択 | `goose-providers` 抽象 + `goose-local-inference` | crates/goose-providers |
| GitHub 連携 | 未確認 | — |
| 利用料金 | OSS 無料。プロバイダ料金は別途 | LICENSE |
| 権限制御 | **層として明快** (inspector/judge/store + ルール UI) | crates/goose/src/permission |

## リスクと前提

- `ui/desktop` (TS) と Rust コアの二言語構成は LunaLabs の多言語方針と親和するが
  統合コストは増える
- AAIF (Linux Foundation) への移行は**利害構造の変化**を意味し、追従先の注視が必要
- recipe・roaming・computer controller など調査余地が大きい

## 推奨 (採用/ラッパー/フォーク/クリーンルーム/独自) と理由

**権限層の設計 (inspector / judge / store) と MCP ファーストの拡張機構を取材する価値が高い**。
LunaLabs の作業エージェントは「権限を妥当に判定し、永続化し、説明できる」ことが求められるため、
この 3 分割はそのまま設計参考になる。goose 自身に隔離実装はなく、goose 自身に隔離実装はなく、goose 自身に隔離実装はなく、OS レベル隔離は Codex CLI の方が重厚なので、
**Goose は権限設計の参照 + MCP 連携の参照**として使い、エージェント本体の採用は
比較試験で判断する。

## 出典

- clone: `C:\Users\neko-\AppData\Local\Temp\opencode\goose` (commit 3bd8520)
- `README.md`, `LICENSE`, `crates/`, `deny.toml`
- `crates/goose/src/permission/{permission_inspector,permission_judge,permission_store}.rs`,
  `crates/goose/src/config/permission.rs`,
  `documentation/docs/guides/managing-tools/tool-permissions.md`,
  `documentation/docs/mcp/container-use-mcp.md`

## 確信度 (high/medium/low) と未検証事項

- high: Rust ワークスペース構成・権限層の存在・MCP クレート・活発な保守・AAIF 移行
- low: ヘッドレス運用・ログ・キャンセル・GitHub 連携・課金・既定の権限ルール
- 未検証: 依存の重大度、既知 CVE、ビルド・実行、container-use-mcp の実体

## 次アクション

1. `permission/inspector`・`judge`・`store` を精読し、**権限判定フローを仕様化**する (最優先)
2. `container-use-mcp.md` を読み、隔離の実体 (Docker? bwrap?) を確認する
3. `state_machine` + `ops_tool_approval` でツール承認の状態遷移を書き出す
4. `goose-providers` の抽象を Bang!/Lang のモデル層と比較する
