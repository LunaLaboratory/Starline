# 02-openhands

- カテゴリ: A (解析) + C (評価) + セキュリティポストチャー
- 対象: OpenHands — https://github.com/All-Hands-AI/OpenHands
- 版: `package.json` version **1.26.0**・commit `e0a26af` (shallow clone、最終 commit 日 2026-10-10)
- 確認日: 2026/10/10
- 実行者: tsukikage (Supervisor が自解析)

## 要約 (3行以内)

旧来の Python エージェントから **TypeScript モノレポ "Agent Canvas"** へ移行した
「コーディングエージェントの統制センター」。README によれば OpenHands / Claude Code /
Codex / Gemini / Pi / OpenCode など **ACP 互換エージェントを local・remote・cloud の
backend 横断で実行**する。**LunaLabs の Supervisor 構成と最も目的が近い**候補。

## アーキテクチャ (層・モジュール・エントリポイント)

ソースは `src/` 直下 (packages/apps ではない)。構成要素:

| 領域 | 内容 |
|---|---|
| `src/` | React + react-router + Vite + Vitest の Web アプリ本体 |
| `electron/` | デスクトップ (`lib/window-url-policy.mjs` でウィンドウ URL 制限) |
| `bin/`, `docker/`, `helm/` | 実行・配布 (Helm chart `agent-canvas` に `rbac.yaml`) |
| `specs/`, `docs/` | 仕様とドキュメント |
| `tools/`, `utils/`, `scripts/`, `tests/`, `examples/` | 補助 |
| `.github/workflows/` | 12+ (ci/docker/desktop-{linux,macos,windows}/mock-llm-e2e/npm-publish ほか) |

クラウド連携として `src/api/cloud/sandbox-service.api.ts`・`use-cloud-sandbox.ts` が存在
(cloud sandbox の自動 resume を含む)。

## 制御フロー

「エージェントの統制」が主題なので、フローは
**設定 → backend 選択 (local/remote/cloud) → エージェント起動 → 実行監視 → 成果物 (diff) 確認**。
`src/components/features/chat`, `diff-viewer/editor-container.tsx`,
`conversation-tabs/tab-container.tsx` が UI フローを構成。
`use-automation-permissions.ts` が自動化の権限を制御する。

## 拡張点 (プラグイン・ツール・MCP)

- `tests/e2e/canvas-extensions/app-backend-sandbox.spec.ts` → **canvas extensions** という
  拡張機構がある。ただしこの spec は HTTP/WebSocket の origin と cookie を記録する
  **iframe/origin 隔離の E2E** であり、**エージェント実行の隔離とは別物** (レビュー R2 で訂正)
- ACP 互換エージェントの接続 (README 明記)
- Playwright の **bind-policy** 設定 (`playwright.bind-policy.config.ts`) →
  テスト時のネットワーク bind を制限する独自規約

## ランタイム要件 (言語・依存・LLMプロバイダ・認証の扱い)

TypeScript / Vite / React / react-router / Vitest / Stryker (mutation test) / Tailwind /
Electron。`package-lock.json` 794KB (依存は大規模)。
`hero.ts` がエントリポイントの一つと推定。`.env.sample` に環境変数の雛形。
**未検証**: 必要 LLM キー・課金・認証の詳細。

## サンドボックス・権限・ログ・キャンセル

- `src/api/cloud/sandbox-service.api.ts` + `use-cloud-sandbox-auto-resume.ts` → **cloud sandbox**
- `__tests__/scripts/docker-session-key-policy.test.ts` → docker セッション鍵のポリシー
- `electron/lib/window-url-policy.mjs` (+ test) → Electron のウィンドウ URL 制限
- `helm/agent-canvas/templates/rbac.yaml` → Kubernetes RBAC
- 権限: `src/hooks/use-automation-permissions.ts` (自動化の権限)
- ログ・キャンセルの専門モジュールは名前からは検出されない

## ライセンス (種別・表示義務・サブコンポーネントの注意)

MIT License / Copyright © 2025 OpenHands contributors。派生物・再ライセンス可。
著作権表示とライセンス文の保持が必須。

## 保守状況 (最終リリース・commit 頻度・contributor 数・issue 対応)

- 最終 commit 日 **2026-10-10** (clone 当日) → **極めて活発**
- `.release-please-manifest.json` + `release-please-config.json` → 自動リリース運用
- CI が desktop 3 OS・docker・mock-llm-e2e まで整備
- README に beta ステータスの明記

## セキュリティ評価 (既知CVE/advisory・依存の重大度・秘密情報の扱い・攻撃面・証拠)

- セキュリティ関連の実装痕跡: cloud sandbox・docker session key policy・
  Electron window URL policy・Helm RBAC・Playwright bind policy
- `__tests__/api/cloud/sandbox-service.test.ts` が存在
- **既知 CVE/advisory の確認は未実施**
- 攻撃面: Web アプリ + Electron + cloud API + Helm/K8s デプロイ。
  remote/cloud backend への認証情報の扱いは要確認
- 依存の重大度監査は未実施

## LunaLabs 要件との対照

| 評価軸 | 所見 | 証拠 |
|---|---|---|
| ヘッドレス実行 | Web アプリ + Electron + bin/docker/helm | README, docker/, helm/ |
| コンテナ・サンドボックス隔離 | cloud sandbox API + docker は存在。**backend sandbox の実体は未確認** | sandbox-service.api.ts (spec は origin 隔離) |
| ログ | 未確認 (会話 UI はある) | — |
| キャンセル | 未確認 | — |
| モデル選択 | ACP 互換の複数エージェントを選択する構造 | README |
| GitHub 連携 | 未確認 | — |
| 利用料金 | cloud backend は課金の可能性 | README (cloud backends) |
| 権限制御 | automations の権限フック | use-automation-permissions.ts |

## リスクと前提

- Python → TypeScript の大移行直後であり、**旧 Python 実装の資料が多数流通している**
  (ネット情報との齟齬に注意)
- beta ステータス。破壊的変更の可能性
- remote/cloud backend を使う場合、LunaLabs の「1台に見せる」要件と衝突しうる

## 推奨 (採用/ラッパー/フォーク/クリーンルーム/独自) と理由

**最優先で比較試験に載せるべき候補**。LunaLabs の「Supervisor 1体 + 10〜30作業エージェント」
という目的に対し、**multi-agent 統制センター**として設計思想が一致し、かつ
cloud sandbox と docker を持ち、canvas extensions で拡張できる (ただし backend sandbox の実体は未確認)。
ただし beta で破壊的変更リスクがあり、LunaLabs の NW 要件 (NAT・DNS 全面仲介・内外同名) と
cloud backend の相性は要検証。結論は 2〜3 件の同一タスク比較試験で出す。

## 出典

- clone: `C:\Users\neko-\AppData\Local\Temp\opencode\openhands` (commit e0a26af)
- `README.md`, `LICENSE`, `src/` 構造, `.github/workflows/`
- `src/api/cloud/sandbox-service.api.ts`, `src/hooks/use-automation-permissions.ts`,
  `electron/lib/window-url-policy.mjs`, `helm/agent-canvas/templates/rbac.yaml`,
  `tests/e2e/canvas-extensions/app-backend-sandbox.spec.ts`

## 確信度 (high/medium/low) と未検証事項

- high: TypeScript モノレポへの移行・MIT・multi-agent 統制の方向性・cloud sandbox の存在・活発な保守
- low: ログ・キャンセル・GitHub 連携・課金・認証の詳細
- 未検証: 依存の重大度、既知 CVE、ビルド・実行、canvas extensions の権限モデル

## 次アクション

1. `docs/` と `specs/` を読み、Agent Canvas の backend 一覧と隔離方式を仕様化する (W-RE)
2. `app-backend-sandbox.spec.ts` を読み、隔離の実際の強度を確認する
3. **OpenCode / Codex CLI との 3 件同一タスク比較試験**を設計する (catalog §1 の選び方)
4. cloud backend を使わず local backend のみで運用できるかを確認する (LunaLabs の NW 要件)
