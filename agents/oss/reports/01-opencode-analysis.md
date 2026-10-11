# 01-opencode

- カテゴリ: A (解析) + C (評価) + セキュリティポストチャー
- 対象: OpenCode — https://github.com/anomalyco/opencode
- 版・commit: `055d95b` (shallow clone、最終 commit 日 2026-10-09)
- 確認日: 2026/10/10
- 実行者: tsukikage (Supervisor が自解析。サブエージェントはレート制限で全滅)

## 要約 (3行以内)

TypeScript モノレポ (32 パッケージ・6,630 ファイル / .ts 2,738) の AI コーディングエージェント基盤で、
CLI・TUI・デスクトップ・Web コンソール・HTTP サーバーを単一の `core` の上に乗せている。
権限 (`core/src/permission.ts` 12KB)・ツール (`core/src/tool`)・モデル抽象 (`packages/llm`)・
プラグイン (`packages/plugin`)・コンテナ (`packages/containers`) が層として分離されている。
MIT で派生の自由度が高く、LunaLabs の作業エージェント層として**ラッパー候補**。

## アーキテクチャ (層・モジュール・エントリポイント)

`packages/` 配下に 31 パッケージ。主要なもの:

| パッケージ | 役割 (ファイル数から推定) |
|---|---|
| `core` | 中核 (tool 19・session 18・permission.ts 12KB) |
| `opencode` | 本体 (src/tool 25・src/session 20・src/cli/cmd/run 37・src/acp) |
| `tui` | ターミナル UI (routes/session/permission.tsx 24KB) |
| `app` | Web アプリ (context/permission.tsx 16KB・pages/session) |
| `console` | Web コンソール |
| `server` | HTTP サーバー (routes/instance/httpapi/groups・handlers) |
| `llm` | モデル抽象 |
| `plugin` | プラグイン機構 |
| `protocol` | プロトコル定義 |
| `containers` | **CI 用ビルドイメージ** (GitHub Actions の `job.container` 用。実行時隔離ではない) |
| `identity` | 認証 |
| `desktop` | デスクトップアプリ |
| `http-recorder` / `httpapi-codegen` / `function` / `codemode` / `script` | 補助 |
| `web` | ドキュメント (docs/ja|ru|fr|de|es|ar ほか permissions.mdx を各言語で保持) |

テストが同等の層に存在 (`opencode/test/{tool,session,mcp,acp}`, `core/test/permission.test.ts`)。

## 制御フロー

`cli/cmd/run` (37 ファイル) が実行入口。`core/src/session` がセッション状態を持ち、
`core/src/tool` がツール群、`core/src/permission.ts` が実行許可の判定を行う。
`src/acp` が ACP (Agent Client Protocol) 実装で、`test/acp/permission.test.ts` (13.9KB) がある。
サーバーは `server/routes/instance/httpapi/{groups,handlers}` で typed HTTP API を提供し、
codegen (`httpapi-codegen`) でクライアント (`client`, `sdk`, `sdk-next`) を生成する構成。

## 拡張点 (プラグイン・ツール・MCP)

- `packages/plugin` (プラグイン機構)
- `packages/opencode/src/tool` + `core/src/tool` (ツール、テスト 39 ファイル)
- `test/mcp` (11 テスト) と `src/acp` により MCP / ACP 両方の接続点を持つ
- `packages/llm` がプロバイダ抽象 (モデル一覧スナップショットを CI で生成: `models-snapshot.yml`)

## ランタイム要件 (言語・依存・LLMプロバイダ・認証の扱い)

TypeScript モノレポ。`package.json` 6.2KB。`.husky` + oxlint + prettier 構成。
Node 系ランタイムを前提と推定されるが `.nvmrc` の有無は未確認。
LLM プロバイダは `packages/llm` が抽象化。認証は `packages/identity`。
**未検証**: 実行に必要な API キー・課金体系 (静的解析のみ)。

## サンドボックス・権限・ログ・キャンセル

- 権限: `core/src/permission.ts` (12KB) + ACP 権限 (`acp/permission.ts` 7.9KB) +
  UI 側 (tui 24KB・app 16KB・footer 14.8KB) + `specs/v2/provider-policy.md` (9KB)
- **サンドボックス: 実質なし**。`packages/containers/README.md` は
  「Prebuilt images intended to speed up GitHub Actions jobs (CI 用)」であり実行時隔離ではない。
  `SECURITY.md` には "If you need true isolation, run OpenCode inside a Docker container or VM" と
  明記されており、**隔離は利用者側の責任**という設計
- OS レベルサンドボックス (seccomp/landlock/bubblewrap) の専門モジュールは名前からは検出されない
- GitHub 連携: `packages/opencode/src/cli/cmd/github.ts` が存在 (実装済み)
- ログ・キャンセル: `http-recorder` (HTTP 記録) が観測点。専用のキャンセル/ログモジュールは
  名前からは確認できない
- **未検証**: 権限デフォルト値・コード精読 (静的解析のみ)

## ライセンス (種別・表示義務・サブコンポーネントの注意)

MIT License / Copyright (c) 2025 opencode。派生物・再ライセンス可。
著作権表示とライセンス文の保持が必須。サブコンポーネントの追加依存の同定は
`package.json` の依存一覧精読が未実施のため**未検証**。

## 保守状況 (最終リリース・commit 頻度・contributor 数・issue 対応)

- shallow clone のため commit 頻度・contributor 数は計測不可
- 最終 commit 日 2026-10-09 → **活発**
- CI が 12 以上 (containers/deploy/docs-locale-sync/generate/models-snapshot/nix-eval ほか)
- SECURITY.md・CONTRIBUTING.md・AGENTS.md・CONTEXT.md が同梱
- i18n ドキュメント (20 言語) を CI で同期する運用は大規模プロジェクトの証跡

## セキュリティ評価 (既知CVE/advisory・依存の重大度・秘密情報の扱い・攻撃面・証拠)

- `.gitleaksignore`・`.oxlintrc.json`・SECURITY.md が存在 (秘密情報検出の意識)
- ドキュメントサイトが多言語で「permissions」を明示 → 権限モデルが公開・整備されている
- **既知 CVE/advisory の確認は未実施** (今回の作業範囲は静的解析まで)
- 攻撃面: HTTP サーバー (`packages/server`) とプラグイン機構が主な入口。
  プラグインの権限分離の詳細は未検証
- 依存の重大度監査 (npm audit 相当) は未実施

## LunaLabs 要件との対照

| 評価軸 | 所見 | 証拠 |
|---|---|---|
| ヘッドレス実行 | CLI + HTTP サーバーで可能と推定 | `cli/cmd/run`, `packages/server` |
| コンテナ・サンドボックス隔離 | **なし** (containers は CI 用。SECURITY.md は Docker/VM を推奨) | packages/containers/README.md, SECURITY.md |
| ログ | HTTP 記録あり。実行ログの構造は未確認 | packages/http-recorder |
| キャンセル | 未確認 | — |
| モデル選択 | `packages/llm` + models スナップショットで明示的 | packages/llm, CI models-snapshot |
| GitHub 連携 | **実装済み** (cli/cmd/github.ts) | packages/opencode/src/cli/cmd/github.ts |
| 利用料金 | OSS 本体は無料。プロバイダ料金は別途確認が必要 | LICENSE (MIT) |
| 権限制御 | `core/permission.ts` + ACP permission + UI 承認 | 上記 |

## リスクと前提

- `anomalyco/opencode` は本家 `sst/opencode` 系譜の fork と推定されるが、**関係性は未確認**
- 日本語を含む 20 言語ドキュメントの同梱は repo 容量を押し上げる (clone が重い)
- TypeScript + Effect (`effect-drizzle-sqlite`, `effect-sqlite-node`) 構成は
  習熟コストが高い可能性がある

## 推奨 (採用/ラッパー/フォーク/クリーンルーム/独自) と理由

**GitHub 連携と権限層は参照、隔離は自前で用意する** (一部採用 + クリーンルーム)。
`cli/cmd/github.ts` を持つ数少ない候補であり、ruleset 既定 deny の権限設計
(`core/src/permission.ts`) も LunaLabs の二段構え (report 08 §5.2) に合致する。
一方で**実行時隔離を持たない** (CI イメージのみ。SECURITY.md が Docker/VM を推奨) ため、
LunaLabs は W-RE の隔離仕様 (report 08 §5.1) を自分で実装して組み合わせる必要がある。
全体としての**全面採用ではなく、権限設計と GitHub 連携を仕様の参考**にする。

## 出典

- clone: `C:\Users\neko-\AppData\Local\Temp\opencode\opencode` (commit 055d95b)
- `packages/` 一覧、`LICENSE`, `README.md`, `.github/workflows/*`
- `packages/core/src/permission.ts`, `packages/core/src/tool/`, `packages/opencode/src/acp/`

## 確信度 (high/medium/low) と未検証事項

- high: ディレクトリ構成・ライセンス・言語構成・CI 構成・権限モジュールの存在
- low: 実際の権限デフォルト・サンドボックス強度・ヘッドレス運用の可否・GitHub 連携の深さ・料金
- 未検証: 依存関係の重大度、既知 CVE、ビルド・実行、本家との fork 関係

## 次アクション

1. `core/src/permission.ts` と `acp/permission.ts` を精読し権限モデルを仕様化する (W-RE)
2. `packages/containers` の隔離方式を確認する (OS レベルか Docker か)
3. `packages/llm` のプロバイダ抽象を Lang/Bang! のモデル層と比較する
4. OpenHands / Codex CLI との 3 件比較試験 (catalog §1 の選び方に従う)
