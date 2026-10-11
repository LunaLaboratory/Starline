# otel-clean

OpenTelemetry の OTLP データモデル・OTLP/JSON codec・W3C Trace Context propagator・
Collector パイプライン骨格を、Go 標準ライブラリのみでクリーンルーム実装したモジュール。

| 項目 | 値 |
|---|---|
| モジュール | `github.com/example/otel-clean` |
| Go | 1.27 (外部依存ゼロ・`go.mod` の require は空) |
| ライセンス | Apache-2.0 (`LICENSE` 参照) |
| 状態 | 骨格完成・`go build ./...`・`go test ./...` 全通過 (詳細は `STATUS.md`) |

## 目的

上流の仕様 (opentelemetry-proto の proto 定義・OTLP specification・W3C Trace Context
Level 1 Recommendation) を読み、理解した上で独自に実装し直すこと。相互運用可能な
テレメトリ送出の最小核を持ち、Collector 本体の組込是非を判断する材料とすること。
設計判断と非目標は `SPEC.md` に分離している。

**上流コードは一切コピーしていない。** 実装は公開仕様のみに基づく。上流
OpenTelemetry 3 repo (opentelemetry-proto / opentelemetry-specification /
opentelemetry-collector) も Apache-2.0 であり、LICENSE が同じであることは
相互運用時の障壁が小さいことを意味する (上流の SPDX 短縮ヘッダ規約
`// SPDX-License-Identifier: Apache-2.0` は本プロジェクトでは採用していない)。

## レイアウト

```
cmd/otlp-cli/             CLI: 1 payload を読みパイプラインに通して写出し
internal/otlp/model/      traces/metrics/logs データモデル + Validate
internal/otlpjson/        OTLP/JSON codec (hex ID・整数 enum・64bit 文字列)
internal/tracectx/        W3C Trace Context (traceparent / tracestate)
internal/collector/       パイプライン骨格 (Receiver/Processor/Exporter)
testdata/                 traces.json / metrics.json / logs.json フィクスチャ
```

## 使い方

### ビルドとテスト

```sh
go build ./...
go test ./...
```

外部依存はないのでネットワークなしで `go test ./...` が完走する。

### CLI (otlp-cli)

OTLP/JSON を 1 文 stdin から読み、collector パイプライン (MemoryReceiver ->
BatchProcessor -> MemoryExporter) に通して stdout に OTLP/JSON で書き出す。

```sh
go run ./cmd/otlp-cli -stats -indent "  " < testdata/traces.json
```

```
otlp-cli: records=2 received=2 exported=2 dropped=0 batches=2 flushed=0
```

| フラグ | 既定 | 意味 |
|---|---|---|
| `-signal` | `auto` | envelope 種別 (`auto`/`traces`/`metrics`/`logs`)。auto はトップレベルキーから推定 |
| `-batch-size` | 16 | BatchProcessor が emit する件数。0 で pass-through (shutdown 時 flush のみ) |
| `-batch-timeout` | 0 | 最古レコードの経過時間で emit。0 で無効 |
| `-chunk` | 8 | receiver が 1 バッチで流す件数 |
| `-indent` | 空 | 指定単位で pretty print |
| `-stats` | off | stderr に処理枚数サマリ |

注: PowerShell には `<` リダイレクトがない。`Get-Content testdata\traces.json | go run ./cmd/otlp-cli` を使う。

### ライブラリとして

```go
// OTLP/JSON をデコード
td, err := otlpjson.DecodeTraces(data)
if err := td.Validate(); err != nil { /* 意味検査 */ }

// traceparent を inject / extract
p := tracectx.Propagator{}
sc, _ := p.Extract(tracectx.MapCarrier(headers))
_ = p.Inject(out, sc.Child())
```

## 制限 (要約)

- OTLP/**JSON のみ**。protobuf wire・gRPC (4317)・HTTP トランスポート (4318) は対象外。
- W3C Trace Context は **Level 1**。Level 2 の random flag は未実装。
- profiles signal・exponentialHistogram・summary データ型は未モデル (未知フィールドとして無視)。
- Collector は**骨格**。Factory パターン・設定ファイル・component ライフサイクル・
  connector・再送/キューは未実装。

詳細な実装範囲・非目標・設計判断は `SPEC.md`、現状と既知の制限は `STATUS.md` を参照。

## 開発方法

- 新規パッケージは `internal/` 配下。CLI は `cmd/`。
- テストは標準 `testing` のみ。`testdata/` のフィクスチャは round-trip (decode ->
  marshal -> decode) でバイト一致を検査する。
- コミット前に `gofmt`・`go vet ./...`・`go test ./...` を通すこと。
