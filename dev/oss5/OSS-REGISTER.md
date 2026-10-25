# OSS-REGISTER — [asagiri](list/asagiri.md) (projects/software/oss5/)

`agents/docs/LunaLabs-Popular-OSS-Catalog.md` §5 の全10 OSS。
ライセンスは **A1 レポートで LICENSE ファイル実読**により確認する (記憶での断定はしない)。

| ID | OSS | URL | 用途 | 推定ライセンス (未確認) | 採用方式 (候補) | 状態 |
|---|---|---|---|---|---|---|
| TRV | Trivy | https://github.com/aquasecurity/trivy | 脆弱性・設定・秘密情報スキャン | Apache-2.0 (要確認) | 採用 or ラッパー / 中核は CLEAN 候補 | A1 投入済 |
| SYF | Syft | https://github.com/anchore/syft | SBOM (SPDX/CycloneDX) 生成 | Apache-2.0 (要確認) | 採用 / ラッパー | A1 投入済 |
| GRP | Grype | https://github.com/anchore/grype | SBOM からの脆弱性検査 | Apache-2.0 (要確認) | 採用 / ラッパー | A1 投入済 |
| SEM | Semgrep | https://github.com/semgrep/semgrep | 静的解析・セキュリティルール | LGPL-2.1 (要確認) | **copyleft: 要ユーザー確認** / CLEAN 候補 | A1 投入済 |
| OTL | OpenTelemetry | https://github.com/open-telemetry/opentelemetry | ログ・メトリクス・トレース標準 | Apache-2.0 (要確認。言語repoで異なる) | 採用 (SDK) / Collector は CLEAN 候補 | A1 投入済 |
| PRO | Prometheus | https://github.com/prometheus/prometheus | メトリクス収集・監視 | Apache-2.0 (要確認) | 採用 / ラッパー | A1 投入済 |
| GRA | Grafana | https://github.com/grafana/grafana | 可観測性ダッシュボード | **AGPL-3.0 (要確認)** | **copyleft: 要ユーザー確認** / CLEAN 候補 | A1 投入済 |
| KUB | Kubernetes | https://github.com/kubernetes/kubernetes | コンテナオーケストレーション | Apache-2.0 (要確認) | 将来候補・過剰評価 | A1 投入済 |
| MOB | Docker/Moby | https://github.com/moby/moby | コンテナ実行基盤 | Apache-2.0 (要確認) | 採用 (エージェント環境分離) | A1 投入済 |
| NIX | Nix | https://github.com/NixOS/nix | 再現可能ビルド・開発環境 | LGPL-2.1 (要確認) | **copyleft: 要ユーザー確認** / CLEAN 候補 | A1 投入済 |

## リスク管理 (母方針 §5.3・§9.2)

- クリーンルームリライトは「仕様の理解 + 独立実装」。上流コードのコピーは行わない
- GPL/LGPL/AGPL/MPL を含むコードの取り込み・派生物の配布は**ユーザー確認後**に判断
- SBOM 生成物 (Syft)・スキャン結果 (Trivy/Grype) に秘密情報が混入しないよう出力前に確認する
- 再配布はライセンスと法令の範囲内のみ

## 更新規則

- 記載の変更は Supervisor のみ。確認日と出典を必ず残す
- A1 レポートの確認結果は本表の「採用方式」と「状態」を更新して反映する

## 履歴

- 2026/10/10/(utc+9)/07/10/00: 台帳作成 (§5 全10件)。推定ライセンスは要確認扱い
