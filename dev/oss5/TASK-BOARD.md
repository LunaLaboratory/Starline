# TASK-BOARD — Supervisor [asagiri](list/asagiri.md) (projects/software/oss5/)

母方針: `agents/docs/LunaLabs-Agent-Supervisor-Operations.md`。
対象: `agents/docs/LunaLabs-Popular-OSS-Catalog.md` §5 (セキュリティ・監視・運用) の全10 OSS。
依頼 (ユーザー・全権委任): **解析・分析・リバースエンジニアリング・評価・クリーンルームリライト・セキュリティテスト**を全 OSS へ実施。サブエージェントは出せるだけ出して継続する。

## 凡例

- 型: `A`=解析/分析/RE/評価 (レポート) / `B`=クリーンルームリライト (コード) / `S`=セキュリティテスト
- 状態: `BACKLOG` / `READY` / `IN_PROGRESS` / `REVIEW` / `ACCEPTED` / `BLOCKED` / `REJECTED`
- 依存: `INDEPENDENT` / `UPSTREAM_REQUIRED` / `REVIEW_ONLY`
- 優先度: P1=基盤 / P2=独立タスク / P3=実験

## Wave 1 (A: 解析・分析・RE・評価) — 10並列

| ID | OSS | 状態 | 依存 | 成果物 |
|---|---|---|---|---|
| TRV-A1 | Trivy | IN_PROGRESS | INDEPENDENT | `projects/software/oss5/reports/TRV-A1-analysis.md` |
| SYF-A1 | Syft | IN_PROGRESS | INDEPENDENT | `projects/software/oss5/reports/SYF-A1-analysis.md` |
| GRP-A1 | Grype | IN_PROGRESS | INDEPENDENT | `projects/software/oss5/reports/GRP-A1-analysis.md` |
| SEM-A1 | Semgrep | IN_PROGRESS | INDEPENDENT | `projects/software/oss5/reports/SEM-A1-analysis.md` |
| OTL-A1 | OpenTelemetry | IN_PROGRESS | INDEPENDENT | `projects/software/oss5/reports/OTL-A1-analysis.md` |
| PRO-A1 | Prometheus | IN_PROGRESS | INDEPENDENT | `projects/software/oss5/reports/PRO-A1-analysis.md` |
| GRA-A1 | Grafana | IN_PROGRESS | INDEPENDENT | `projects/software/oss5/reports/GRA-A1-analysis.md` |
| KUB-A1 | Kubernetes | IN_PROGRESS | INDEPENDENT | `projects/software/oss5/reports/KUB-A1-analysis.md` |
| MOB-A1 | Docker/Moby | IN_PROGRESS | INDEPENDENT | `projects/software/oss5/reports/MOB-A1-analysis.md` |
| NIX-A1 | Nix | IN_PROGRESS | INDEPENDENT | `projects/software/oss5/reports/NIX-A1-analysis.md` |

各 A1 のスコープ: ライセンス実確認 / モジュール構成 / 中核コンポーネントの制御フローと
内部構造 (静的リバースエンジニアリング) / 依存関係とサプライチェーン / ビルド・リリース構成 /
拡張点 / LunaLabs での採用評価 (採否・方式・リスク) / クリーンルームリライト候補コンポーネントの選定。

## Wave 2 (B: クリーンルームリライト) — A1 完了後に10並列予定

| ID | OSS | 状態 | 依存 | 成果物 |
|---|---|---|---|---|
| TRV-B1 | Trivy | BACKLOG | UPSTREAM: TRV-A1 | `projects/software/oss5/projects/trivy-clean/` |
| SYF-B1 | Syft | BACKLOG | UPSTREAM: SYF-A1 | `projects/software/oss5/projects/syft-clean/` |
| GRP-B1 | Grype | BACKLOG | UPSTREAM: GRP-A1 | `projects/software/oss5/projects/grype-clean/` |
| SEM-B1 | Semgrep | BACKLOG | UPSTREAM: SEM-A1 | `projects/software/oss5/projects/semgrep-clean/` |
| OTL-B1 | OpenTelemetry | BACKLOG | UPSTREAM: OTL-A1 | `projects/software/oss5/projects/otel-clean/` |
| PRO-B1 | Prometheus | BACKLOG | UPSTREAM: PRO-A1 | `projects/software/oss5/projects/prometheus-clean/` |
| GRA-B1 | Grafana | BACKLOG | UPSTREAM: GRA-A1 | `projects/software/oss5/projects/grafana-clean/` |
| KUB-B1 | Kubernetes | BACKLOG | UPSTREAM: KUB-A1 | `projects/software/oss5/projects/kubernetes-clean/` |
| MOB-B1 | Docker/Moby | BACKLOG | UPSTREAM: MOB-A1 | `projects/software/oss5/projects/moby-clean/` |
| NIX-B1 | Nix | BACKLOG | UPSTREAM: NIX-A1 | `projects/software/oss5/projects/nix-clean/` |

### Wave 2 バッチ2 結果 (2026/10/11・Supervisor 検証済み)

| ID | プロジェクト | files | 検証 |
|---|---|---|---|
| OTL-B1 | `projects/otel-clean/` | 31 | `go build` OK・`go test` OK |
| PRO-B1 | `projects/prometheus-clean/` | 26 | 同上 (scrape 骨格は未実装・非目標として明記) |
| GRA-B1 | `projects/grafana-clean/` | 27 | 同上 (53 テスト) |
| SEM-B1 | `projects/semgrep-clean/` | 補完中 | 中断からの補完作業中 |

`B2` (第2コンポーネント分割・テストスイート) は B1 のスコープが大きい OSS に限って追加する。
Grafana は **AGPL-3.0**・Semgrep・Nix は **LGPL-2.1** のため copyleft 伝播を扱い方が分かれる。
ライセンス方針の確認前に統合はしない (母方針 §5.3)。

## Wave 3 (S: セキュリティテスト) — B1 完了後

| ID | 対象 | 状態 | 依存 | 成果物 |
|---|---|---|---|---|
| TRV-S1 | trivy-clean | BACKLOG | UPSTREAM: TRV-B1 | `projects/software/oss5/reports/TRV-S1-sectest.md` |
| SYF-S1 | syft-clean | BACKLOG | UPSTREAM: SYF-B1 | `projects/software/oss5/reports/SYF-S1-sectest.md` |
| GRP-S1 | grype-clean | BACKLOG | UPSTREAM: GRP-B1 | `projects/software/oss5/reports/GRP-S1-sectest.md` |
| SEM-S1 | semgrep-clean | BACKLOG | UPSTREAM: SEM-B1 | `projects/software/oss5/reports/SEM-S1-sectest.md` |
| OTL-S1 | otel-clean | BACKLOG | UPSTREAM: OTL-B1 | `projects/software/oss5/reports/OTL-S1-sectest.md` |
| PRO-S1 | prometheus-clean | BACKLOG | UPSTREAM: PRO-B1 | `projects/software/oss5/reports/PRO-S1-sectest.md` |
| GRA-S1 | grafana-clean | BACKLOG | UPSTREAM: GRA-B1 | `projects/software/oss5/reports/GRA-S1-sectest.md` |
| KUB-S1 | kubernetes-clean | BACKLOG | UPSTREAM: KUB-B1 | `projects/software/oss5/reports/KUB-S1-sectest.md` |
| MOB-S1 | moby-clean | BACKLOG | UPSTREAM: MOB-B1 | `projects/software/oss5/reports/MOB-S1-sectest.md` |
| NIX-S1 | nix-clean | BACKLOG | UPSTREAM: NIX-B1 | `projects/software/oss5/reports/NIX-S1-sectest.md` |

セキュリティテストは**自分たちの成果物 (クリーンルーム実装) と上流の宣告済みセキュリティ姿勢**に対して行う。
相手サービスへの負荷・侵入・認証突破・脆弱性悪用は禁止。

## 受け入れ (母方針 §7)

- [ ] レポートが出典 (URL/commit/ファイルパス) と確信度を持つ
- [ ] ライセンスは LICENSE ファイルの実読で確認 (記憶で断定しない)
- [ ] コードの無断コピーがない (来歴記録)
- [ ] 実装者と別エージェントの REVIEW
- [ ] Supervisor が成果物を確認して ACCEPTED/REJECTED を決定

## 履歴

- 2026/10/10/(utc+9)/07/10/00: 台帳作成。§5 の全10 OSS を Wave 1 (A) に投入。
  ユーザー全権委任により派遣を継続する
