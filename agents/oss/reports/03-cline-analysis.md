# 03-cline

- カテゴリ: A (解析) + C (評価) + セキュリティポストチャー
- 対象: Cline — https://github.com/cline/cline
- 版・commit: `bf71bf7` (shallow clone、最終 commit 日 2026-10-09)
- 確認日: 2026/10/10
- 実行者: tsukikage (Supervisor が自解析)

## 要約 (3行以内)

VS Code 拡張 + CLI + desktop + **hub (サーバー)** を持つ TypeScript モノレポ
(4,207 ファイル / .ts 2,509)。**承認 (approval) とコマンド防御 (command-guard)・
サブプロセス隔離・プラグインサンドボックス**が SDK 層に層として実装されている点が最大の特徴。
人間の承認を挟く開発フローの参照実装として価値が高い。Apache-2.0。

## アーキテクチャ (層・モジュール・エントリポイント)

```
apps/
  cli/          (src/commands 38・src/runtime 17・src/acp 15・src/connectors 23)
  vscode/       (src/core/controller/models 38・mcp 10 ほか)
  cline-hub/    (src/server 26・webview UI)
  examples/
sdk/
  packages/core/  (session 17・auth 17・extensions/tools 19・extensions/mcp 21・
                   extensions/tools/executors 18・hub/server 31・hub/client 10)
  packages/shared/・packages/ui/・packages/agents/
evals/  docs/  assets/
```

`apps/cli/src/acp` (15 ファイル) により **ACP (Agent Client Protocol) を CLI 側が話せる**。
`hub/server/handlers/approval-handlers.ts` があり、CLI と IDE の橋渡しをするサーバーを持つ。

## 制御フロー

CLI: `commands/` が入口、`runtime/` が実行基盤、`acp/` がプロトコル。
SDK `packages/core/src/session` がセッション状態、`extensions/tools/*` がツール、
`hub/server` が IDE/CLI 間の中継。

## 拡張点 (プラグイン・ツール・MCP)

- `sdk/packages/core/src/extensions/plugin/plugin-sandbox.ts` (24KB) +
  `plugin-sandbox-bootstrap.ts` (25KB) + test (34KB) → **プラグインを別プロセス/隔離境で動かす**
- `extensions/tools/` (19) と `extensions/tools/executors/` (18) → ツール実行器の差し替え
- `extensions/mcp/` (21) → MCP 連携
- `extensions/agent-plugin` (5) → エージェントプラグイン
- `.proto` ファイル 24 個 → gRPC 境界がある
- サンプル: `sdk/examples/plugins/gitignore-read-files-guard.ts` (6.5KB)、
  `sdk/examples/hooks/PreToolUse_ClineignoreGuard.sh` (6.2KB) → フックの実例が豊富

## ランタイム要件 (言語・依存・LLMプロバイダ・認証の扱い)

TypeScript、bun (`bun.lock`)、Biome (lint/format)、Vitest。
`.nvmrc`・`.tool-versions` で実行時版を固定。`sdk/packages/core/src/auth` (17 ファイル) が認証層。
**未検証**: 必要プロバイダキー・課金。

## サンドボックス・権限・ログ・キャンセル

- `runtime/tools/subprocess-sandbox.ts` (13KB) + test → **サブプロセス隔離**
- `extensions/tools/command-guard.ts` (13.8KB) + test (14KB) + `command-guard-extension` → コマンド防御
- `extensions/plugin/plugin-sandbox.ts` (24KB) → プラグイン隔離
- `apps/cli/src/utils/approval.ts` (4.9KB) と `apps/cli/src/tui/components/dialogs/tool-approval.tsx`、
  `sdk/packages/ui/components/agent-approval-card.tsx` → 人間の承認 UI
- `hub/server/handlers/approval-handlers.ts` → 承認のサーバー側
- `docs/sdk/guides/permission-handling.mdx` (5.9KB) → 権限取扱いの公式ガイド
- `apps/cli/src/tests/fixtures/safe-command-no-permission.json` (29KB) → 安全コマンド判定のfixture
- ログ・キャンセルの专门モジュールは名前からは検出されない

## ライセンス (種別・表示義務・サブコンポーネントの注意)

Apache License 2.0。派生物可。**LICENSE・NOTICE の保持と変更声明**が必要。
サードパーティの同定は未実施 (依存が大規模)。

## 保守状況 (最終リリース・commit 頻度・contributor 数・issue 対応)

- 最終 commit 日 2026-10-09 → 活発
- CI: ext-vscode 系 (test/integration/e2e/publish-stable/nightly/legacy/ab-package) と
  cli-publish・desktop-publish/test (3 OS?)・ext-jb-test-integration と多系统
- CHANGELOG.md・CODE_OF_CONDUCT.md・CONTRIBUTING.md・SECURITY.md・AGENTS.md が同梱
- `evals/` と `.greptile`・`.kanban`・`.cline`・`.claude`・`.codex` が開発運用の痕跡

## セキュリティ評価 (既知CVE/advisory・依存の重大度・秘密情報の扱い・攻撃面・証拠)

- `.gitleaks.toml` → 秘密情報検出の設定あり
- 多層防御が名前から確認できる: subprocess-sandbox ・ command-guard ・ plugin-sandbox ・
  approval ・ PreToolUse フックの例
- `SECURITY.md` あり
- **既知 CVE/advisory の確認は未実施**。VS Code 拡張は配布チャネル攻撃のリスクがあるため
  Marketplace 由来の整合性確認は要確認
- 攻撃面: VS Code 拡張・CLI・hub サーバー・gRPC・protobuf 連携
- 依存の重大度監査は未実施

## LunaLabs 要件との対照

| 評価軸 | 所見 | 証拠 |
|---|---|---|
| ヘッドレス実行 | CLI + hub サーバーで可能と推定 | apps/cli, sdk hub/server |
| コンテナ・サンドボックス隔離 | サブプロセス隔離・プラグイン隔離あり。OS コンテナ隔離は別途必要 | subprocess-sandbox.ts, plugin-sandbox.ts |
| ログ | 未確認 | — |
| キャンセル | 未確認 | — |
| モデル選択 | `apps/vscode/src/core/controller/models` (38) と model-catalog (22) | 上記 |
| GitHub 連携 | 未確認 | — |
| 利用料金 | OSS は無料。プロバイダ料金は別途 | LICENSE (Apache-2.0) |
| 権限制御 | **最も充実** (approval + command-guard + フック + ガイド) | 上記 |

## リスクと前提

- SDK の層 (`packages/core`) と IDE 依存が強く、**headless 用途には過剰**な可能性
- bun 依存 (bun.lock) は LunaLabs の Node 前提とずれる可能性
- `.proto`/gRPC と hub サーバーは運用要素が増える

## 推奨 (採用/ラッパー/フォーク/クリーンルーム/独自) と理由

**権限・承認設計の参照実装として最も価値が高い**。
LunaLabs では「作業エージェントにどこまでの権限を与えるか」が中心論点になるため、
`command-guard`・`subprocess-sandbox`・`plugin-sandbox`・approval フローの
**仕様をかんで独自実装する (クリーンルーム)** のが現実的。
エージェント本体としての全面採用は、IDE 依存と bun 前提から見送り候補。

## 出典

- clone: `C:\Users\neko-\AppData\Local\Temp\opencode\cline` (commit bf71bf7)
- `README.md`, `LICENSE`, `apps/`, `sdk/packages/`
- `sdk/packages/core/src/extensions/tools/command-guard.ts`,
  `sdk/packages/core/src/runtime/tools/subprocess-sandbox.ts`,
  `sdk/packages/core/src/extensions/plugin/plugin-sandbox.ts`,
  `apps/cli/src/utils/approval.ts`, `docs/sdk/guides/permission-handling.mdx`

## 確信度 (high/medium/low) と未検証事項

- high: モノレポ構成・Apache-2.0・承認/防御/隔離モジュールの存在・活発な保守
- low: ヘッドレス運用の可否・ログ・キャンセル・GitHub 連携・課金
- 未検証: 依存の重大度、既知 CVE、ビルド・実行、VS Code 版との差異

## 次アクション

1. `command-guard.ts` と `subprocess-sandbox.ts` を精読し、**権限判定ルールを仕様化**する (最優先)
2. `plugin-sandbox.ts` + bootstrap の隔離方式 (プロセス分離? 権限?) を確認する
3. `approval.ts` + `approval-handlers.ts` で承認プロトコルを仕様化する
4. `docs/sdk/guides/permission-handling.mdx` を読み、CLI での等価設定を確認する
