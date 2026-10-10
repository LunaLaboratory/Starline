# OSS-REGISTER (dev/oss4)

LunaLabs §7/§13 の台帳。**採否判断は Wave 1 のレポート到着後**に記入する。
判断材料: ライセンス・保守状況・LunaLabs 要件適性・統合工数・セキュリティ評価。

確認日: 2026-10-10 (初回) / 更新は各判断時

| OSS | URL | version/commit | LICENSE (実物確認) | 用途 | 採否 | 根拠 (report 参照) | 確認日 |
|---|---|---|---|---|---|---|---|
| Playwright | https://github.com/microsoft/playwright | TBD | TBD | E2E 試験基盤 | 保留 | reports/01 + reports/09 | TBD |
| Vitest | https://github.com/vitest-dev/vitest | TBD | TBD | TS/JS ユニットテスト | 保留 | reports/02 | TBD |
| Vite | https://github.com/vitejs/vite | TBD | TBD | Web ビルド/開発サーバー | 保留 | reports/03 + reports/11 | TBD |
| React | https://github.com/facebook/react | TBD | TBD | Web UI 基盤 | 保留 | reports/04 | TBD |
| Next.js | https://github.com/vercel/next.js | TBD | TBD | Web フレームワーク (webui 使用中 14.2.35) | 保留 | reports/05 + reports/10 | TBD |
| Tokio | https://github.com/tokio-rs/tokio | TBD | TBD | Rust 非同期ランタイム | 保留 | reports/06 | TBD |
| Criterion.rs | https://github.com/bheisler/criterion.rs | TBD | TBD | Rust ベンチマーク | 保留 | reports/07 | TBD |
| Renovate | https://github.com/renovatebot/renovate | TBD | TBD (AGPL-3.0 推定) | 依存更新自動化 | 保留 | reports/08 + reports/12 | TBD |

## 判断時の必須確認 (LunaLabs §7)

- ライセンスは repo 単位・依存・サブコンポーネント・配布物まで確認済みか
- 採用/ラッパー/フォーク/クリーンルーム再実装/独自実装の分類を明記したか
- 人気度ではなく要件と実測結果に基づく判断か
- AGPL (Renovate) は派生物・ネットワーク提供の伝播条件を整理したか
