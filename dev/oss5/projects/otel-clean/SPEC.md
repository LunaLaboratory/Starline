# SPEC — otel-clean の実装仕様

正とする仕様: W3C Trace Context Level 1 Recommendation (2021-11-23)・
OpenTelemetry Protocol specification (opentelemetry-proto の proto 定義と
`docs/specification.md`)・OTLP/JSON は proto3 JSON mapping の OTLP 差分規則。
上流コードは参照・コピーともに一切行っていない。

## 1. 実装範囲

### 1.1 データモデル (`internal/otlp/model`)

proto3 定義のフィールドを Go 構造体に 1 対 1 で写す (JSON タグのみ lowerCamelCase)。

| 型群 | 内容 |
|---|---|
| 共通 | `Resource`・`InstrumentationScope`・`KeyValue`・`AnyValue` (7 変種 oneof)・`ArrayValue`・`KeyValueList` |
| traces | `TracesData`/`ResourceSpans`/`ScopeSpans`/`Span`/`SpanEvent`/`SpanLink`/`SpanStatus`、`SpanKind` 6 値・`StatusCode` 3 値・`SpanFlags` |
| metrics | `MetricsData`/`ResourceMetrics`/`ScopeMetrics`/`Metric` (Gauge/Sum/Histogram の oneof)・`NumberDataPoint`/`HistogramDataPoint`・`AggregationTemporality`・`DataPointFlags` |
| logs | `LogsData`/`ResourceLogs`/`ScopeLogs`/`LogRecord`・`SeverityNumber` 24 段階・`LogRecordFlags` |
| ID | `TraceID` (16B)・`SpanID` (8B)。hex case-insensitive。all-zero は不正 |

- 64bit 整数 (`Int64`/`Uint64`) は marshal 時に十進文字列、unmarshal は文字列と数値の両方を受付。
- `Validate` 系は「receivers が適用する意味検査」。重複属性キー・Metric の data oneof 多重設定・
  histogram の bucket 整合 (counts = bounds+1・単調増加・総和 = count)・span の start<=end・
  spanId なき traceId などを検査する。

### 1.2 OTLP/JSON codec (`internal/otlpjson`)

specification の JSON 差分規則 4 点を実装:

1. traceId/spanId は case-insensitive hex 文字列 (base64 ではない)。
2. enum 値は整数のみ。enum 名文字列 (`"SPAN_KIND_SERVER"`) の decode は失敗する。
3. 未知メッセージフィールドは無視 (受信側の規則)。
4. キーは lowerCamelCase。

加えて 64bit 整数は文字列出力・双形式読取。`Write` は HTML エスケープ無し
(URL の `&`/`<` を壊さないため)。空 payload はエラー。`SignalOf` はトップレベルキー
1 つで signal を推定し、0 個または 2 個以上はエラー。

### 1.3 W3C Trace Context (`internal/tracectx`)

- `traceparent` = `version(2)-traceid(32)-parentid(16)-flags(2)`、全フィールド lower hex。
- version `ff` は不正。version 00 は 4 フィールド厳密。version > 00 (未実装 version) は
  "opportunistic" 解析: trace id・parent id・flags の sampled bit のみ読み、以降の trailing
  データは無視。emit は常に `MaxSupportedVersion` (00)。
- all-zero trace id / parent id は不正。大文字 hex は不正 (header は HEXDIGLC 必須)。
- `tracestate` は最大 32 メンバ・key/value 各 256 文字・tenant(241)/system(14)・
  値は printable ASCII (`,` `=` 不可・末尾スペース不可)。空/空白メンバはスキップ。
  traceparent が壊れている場合は tracestate を解析しない。
- `ExtractRestart` は仕様の recovery rules: 壊れたヘッダを削除し新しい trace を始める。
- 新規 trace id は `crypto/rand`。

### 1.4 Collector パイプライン (`internal/collector`)

データフロー `receiver -> [processor]* -> exporter`、全 stage が Record のバッチを扱う。

- `Pipeline.Run`: receiver channel が閉じるか ctx が cancel されるまで駆動。その後
  各 processor の `Flush` で drain (残り chain に通して export)、逆順 shutdown。
  shutdown は `context.WithoutCancel(ctx)` 派生なので cancel 後も flush できる。
- `BatchProcessor`: MaxItems/MaxTime 閾値 (0 で無効・両方 0 で pass-through)。
  MaxItems では「ちょうど MaxItems 件」を emit して超過分はバッファに残す。
  閾値判定は新規 input 到着時と Flush 時のみ (background timer は持たない)。
- `MemoryReceiver`/`MemoryExporter`: CLI とテスト用の in-memory 実装。
- `Stats`: Received/Exported/Batches/Flushed、`Dropped() = Received - Exported`。

### 1.5 CLI (`internal/cli`・`cmd/otlp-cli`)

stdin の OTLP/JSON 1 文を decode -> resource group を 1 Record として pipeline に投入 ->
exporter が集めた Record を signal 別 envelope に再構成して stdout に書く。
`-stats` は stderr にサマリ (stdout は JSON ストリームを汚さない)。

## 2. 非目標

- OTLP/protobuf (wire format)・gRPC transport (4317)・OTLP/HTTP (4318)・gzip。
- Collector の Factory パターン・component ライフサイクル・設定 (confmap)・
  connector・pipeline 間接続・retry/queue/timeout・部分成功 (partial success) の解釈。
- W3C Trace Context Level 2 (random trace flag bit)・Baggage propagator。
- profiles signal (v1development)・EntityRef (v1.6.0〜・Development 成熟度)。
- 実ネットワーク I/O を使う exporter/receiver、並列処理、設定駆動のフィルタ/ルーティング。

## 3. 設計判断

1. **未知フィールドは黙って落とす**: specification の受信側規則に従う。副作用として
   exponentialHistogram/summary など未モデルデータは decode で消える (round-trip で
   元に戻らない)。`otlpjson.UnknownFieldBehavior = "ignore"` で明文化。
2. **Validate は decode と分離**: decoder は wire が許す幅を受付け、pipeline 側が
   妥当性を決める。重複キーのみ双方向で normative なので共有。
3. **BatchProcessor は ticker を持たない**: receiver 駆動の pipeline 形状に合わせ、
   閾値判定は input 到着時と drain 時のみ。テストは fake clock (`setNow`) で実施。
4. **shutdown 時の flush は `context.WithoutCancel`**: cancel された Run でも drain が
   ブロックせず完了する。
5. **Record は interface**: `*TracesData`/`*ResourceSpans` など envelope 階層の各層が
   Record になれる。receiver の送信粒度 (resource group 単位) と CLI の再構成
   (signal 別 envelope) を両立させるため。
6. **traceparent の lower hex チェックは tracectx 側**: OTLP データモデルの hex は
   case-insensitive、HTTP header は HEXDIGLC。責務の違いをパッケージ境界で表現。

## 4. 既知の制限

- `internal/cli` にテストがない (CLI 層は手動 smoke test で確認)。
- tracestate の truncation は仕様推奨の 512 文字を超えるリストを切るだけ。
- Prometheus 互換の OTLP 変換 (delta->cumulative 等) は未実装 (metrics はそのまま通る)。
