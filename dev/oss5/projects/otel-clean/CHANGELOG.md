# CHANGELOG — otel-clean

本プロジェクトの変更履歴。形式は Keep a Changelog に準拠し、SemVer で管理する。

## [0.1.0] - 2026-10-11

プロジェクト初回リリース。OTLP データモデル・OTLP/JSON codec・W3C Trace Context・
Collector パイプライン骨格・CLI を Go 標準ライブラリのみで実装。

### Added

- `internal/otlp/model`: traces/metrics/logs のデータモデル (envelope 階層・
  AnyValue 7 変種・TraceID/SpanID・SeverityNumber 24 段階) と Validate 系
  (重複属性キー・Metric oneof・histogram bucket 整合・span 時刻順・spanId なき traceId)。
- `internal/otlpjson`: OTLP/JSON codec。hex ID・整数 enum・lowerCamelCase・
  未知フィールド無視・64bit 整数の文字列出力と双形式読取・HTML エスケープ無し出力・
  signal 自動推定 (`SignalOf`)。
- `internal/tracectx`: W3C Trace Context Level 1。traceparent の解析 (version 00
  厳密・未実装 version の opportunistic 解析・version ff 拒否・lower hex 強制・
  all-zero 拒否)、tracestate (32 メンバ上限・key/value 文法・OWS スキップ・
  truncation)、inject/extract/restart、`crypto/rand` による trace/span id 生成。
- `internal/collector`: Pipeline (receiver->processors->exporter, drain-flush,
  逆順 shutdown, `context.WithoutCancel` による graceful shutdown)、
  BatchProcessor (MaxItems/MaxTime 閾値・pass-through・fake clock 差し替え)、
  MemoryReceiver/MemoryExporter、Stats。
- `internal/cli`・`cmd/otlp-cli`: OTLP/JSON を stdin から読んでパイプラインに通し
  stdout に書く CLI (`-signal`/`-batch-size`/`-batch-timeout`/`-chunk`/`-indent`/`-stats`)。
- `testdata/`: traces/metrics/logs の OTLP/JSON フィクスチャ (round-trip 検査対象)。
- README.md・SPEC.md・STATUS.md・LICENSE (Apache-2.0)。

### Fixed

- `internal/collector` のテストビルド失敗を解消。未使用 import と未定義 `signalName` を
  含む断片を、`Record` インターフェース (`Signal() model.Signal`) に合わせた実テストに
  置き換え (`batch_test.go` 再作成・`pipeline_test.go` 新規)。BatchProcessor の
  閾値/flush/shutdown/context キャンセルと Pipeline の駆動/drain/フィルタ/エラー伝播/
  graceful shutdown を検証する 18 テストを追加。
