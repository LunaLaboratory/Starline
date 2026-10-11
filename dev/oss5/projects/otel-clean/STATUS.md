# STATUS — otel-clean

最終更新: 2026/10/11 (作業エージェント OTL-PRO-B1-completion)

## 現在の状態

| 検査 | 結果 |
|---|---|
| `go build ./...` | 通過 |
| `go vet ./...` | 通過 |
| `go test ./...` | 全 package 通過 |
| `gofmt -l .` | 指摘なし |

検証環境: Windows 11 / Go 1.27.0 (go1.27.0 windows/amd64)。

## 成果物

| 種別 | 内訳 |
|---|---|
| Go ファイル | 22 (うち `_test.go` 6) |
| テストデータ | 3 (`testdata/{traces,metrics,logs}.json`) |
| `go.mod` | 1 (外部依存ゼロ) |
| ドキュメント | README / SPEC / STATUS / CHANGELOG / LICENSE |

テスト関数数: 78 (model 16・tracestate 15・propagator 16・codec 13・pipeline 11・batch 7)。

パッケージ別:

| package | 役割 | テスト |
|---|---|---|
| `internal/otlp/model` | データモデル・検証・ID | `model_test.go` (外部テスト) |
| `internal/otlpjson` | OTLP/JSON codec | `codec_test.go` (外部テスト・testdata 利用) |
| `internal/tracectx` | W3C Trace Context | `propagator_test.go`・`tracestate_test.go` (内部テスト) |
| `internal/collector` | パイプライン骨格 | `pipeline_test.go`・`batch_test.go` (内部テスト) |
| `internal/cli`・`cmd/otlp-cli` | CLI | テストなし (smoke test で確認) |

## 今回の作業で修正した点

- `internal/collector` のテストがビルド失敗していた (未使用 import・未定義 `signalName`
  を参照する断片)。`Record` インターフェースの実態 (`Signal() model.Signal`) に合わせて
  `batch_test.go` を書き直し、`pipeline_test.go` を新規作成。BatchProcessor の閾値・
  flush・shutdown・context キャンセル、Pipeline の駆動・drain・filter・
  各 stage のエラー伝播・graceful shutdown を検証する 18 テストを実装。

## 既知の制限・ TODO

- `internal/cli` 層の自動テストがない (優先度: 低)。
- OTLP/protobuf・gRPC・HTTP transport は未実装 (SPEC.md の非目標を参照)。
- W3C Trace Context Level 2 (random flag) 未実装。
- conformance test (上流サイトのテストケース) は未実施。

## 次の一手

- OTL-S1 (sectest / セキュリティテスト) タスクで本モジュールの検証。
- 必要なら OTLP/HTTP client (POST /v1/traces) を別タスクで追加。
