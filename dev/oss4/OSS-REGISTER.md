# OSS-REGISTER (projects/software/oss4)

LunaLabs §7/§13 の台帳。**採否判断は Wave 1 のレポート到着後**に記入する。
判断材料: ライセンス・保守状況・LunaLabs 要件適性・統合工数・セキュリティ評価。

確認日: 2026-10-10 (初回) / 更新は各判断時

| OSS | URL | version/commit | LICENSE (実物確認) | 用途 | 採否 | 根拠 (report 参照) | 確認日 |
|---|---|---|---|---|---|---|---|
| Playwright | https://github.com/microsoft/playwright | 1.64.0 (next 1.65.0-next) | Apache-2.0 (実物) | E2E 試験基盤 | 保留→採用推奨 | reports/01 + reports/09 | 2026-10-11 (健全性 97/100。現行版は CVE 対象外。clean-room 候補: selectorParser) |
| Vitest | https://github.com/vitest-projects/software/vitest | 5.0.3 (69e6369) | MIT (実物) | TS/JS ユニットテスト | 保留→採用推奨 | reports/02 | 2026-10-11 (browser モード使用時は 5.0.0-beta.3+ 必須) |
| Vite | https://github.com/vitejs/vite | 8.3.4 (3b72997) | MIT (実物) | Web ビルド/開発サーバー | 保留→限定採用 | reports/03 + reports/11 | 2026-10-11 (rolldown 移行・dev server 6 CVE は 8.3.4 で修正済。HMR プロトコル仕様化は clean-room 候補) |
| React | https://github.com/facebook/react | 19.3.0 (2026-09-09) | MIT (実物) | Web UI 基盤 | 保留→Next.js 経由で採用 | reports/04 | 2026-10-11 (StellaShip 向けは mini-hooks 再実装を提案) |
| Next.js | https://github.com/vercel/next.js | 16.5.0-canary.7 / stable 16.4.0 / 運用 14.2.35 | MIT (license.md 実物) | Web フレームワーク (webui 使用中 14.2.35) | 保留→**更新強く推奨** | reports/05 + reports/10 | 2026-10-11 (**14.2.35 は published advisory 24件該当** (critical 2/high 8)。CSRF warn-only・x-forwarded-host 優先・private IP 遮断なし。即効対策+15.5.24+/16.3.3+ 更新を推奨) |
| Criterion.rs | https://github.com/bheisler/criterion.rs | 0.7.0 (最終) / crates.io 0.8.2 (criterion-rs) | Apache-2.0 OR MIT (実ファイル) | Rust ベンチマーク | **採用 (criterion-rs 0.8.2 主軸)** | reports/07 + reports/14 | 2026-10-11 (唯一 baseline 永続化+統計的変化検出を備える。bheisler 版は移管済み・r² バグは移管先 master でも未修正。B-01 `luna-bench-stats` は資産保持・拡張は条件付) |
| Tokio | https://github.com/tokio-rs/tokio | 1.53.2 (ec01608) | MIT (実物) | Rust 非同期ランタイム | 保留→採用推奨 | reports/06 | 2026-10-11 (状態機械を完全RE・RustSec 4件は全て修正済で影響外。clean-room 候補3件) |
| Renovate | https://github.com/renovatebot/renovate | 44.149.2 (182de27) | **AGPL-3.0-only** (実物確認) | 依存更新自動化 | 保留→実行のみ許可/組込不可 | reports/08 + reports/12 | 2026-10-11 (or-later ではない。製品組み込み・改変・フォーク同梱は派生物全体が AGPL 化。config 注入 GHSA あり) |

## 判断時の必須確認 (LunaLabs §7)

- ライセンスは repo 単位・依存・サブコンポーネント・配布物まで確認済みか
- 採用/ラッパー/フォーク/クリーンルーム再実装/独自実装の分類を明記したか
- 人気度ではなく要件と実測結果に基づく判断か
- AGPL (Renovate) は派生物・ネットワーク提供の伝播条件を整理したか
