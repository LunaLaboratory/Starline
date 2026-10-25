# prometheus-clean

Prometheus の時系列エンジン機能 (Labels+Matcher・インメモリ索引・XOR チャンク符号・
WAL-lite・mini PromQL・exposition format パーサ) を Go 標準ライブラリのみで
クリーンルーム実装したモジュール。

| 項目 | 値 |
|---|---|
| モジュール | `lunalabs.projects/software/oss5/prometheusclean` |
| Go | 1.27 (外部依存ゼロ・`go.mod` の require は空) |
| ライセンス | Apache-2.0 (`LICENSE` 参照) |
| 状態 | 完成・`go build ./...`・`go test ./...` 全通過 (詳細は `STATUS.md`) |

## 目的

上流 Prometheus の設計 (label model・matcher・inverted index・Gorilla 風 XOR チャンク・
WAL・PromQL・text exposition format) を読み、理解した上で独自に実装し直すこと。
組込機器 (Raspberry Pi / CometOS) で動かすことを想定した最小の時系列ストアと
クエリ評価器を持ち、Prometheus 採用の是非を判断する材料とすること。
設計判断と非目標は `SPEC.md` に分離している。

**上流コードは一切コピーしていない。** 実装は公開仕様 (Prometheus のドキュメントおよび
TSDB storage format の公開記述) のみに基づく。上流 Prometheus も Apache-2.0 であり、
LICENSE が同じであることは相互運用時の障壁が小さいことを意味する。

## レイアウト

```
internal/labels/   Label 集合 (ソート済み・FNV-1a hash)・4 種 Matcher
internal/index/    インメモリ逆引き索引 (posting list・交差・再検証)
internal/chunk/    XOR チャンク符号 (delta-of-delta 時刻 + Gorilla 風 XOR 値)
internal/wal/      WAL-lite (32KB page・CRC32・破損末尾打ち切り回復)
internal/tsdb/     Head (chunk 管理・WAL 連携・Replay)
internal/promql/   mini PromQL (lexer/parser/evaluator)
internal/expfmt/   Prometheus text exposition format パーサ
```

全パッケージは `internal/` 配備のため、現状は本モジュール内からのみ import できる。

## 使い方

### ビルドとテスト

```sh
go build ./...
go test ./...
```

外部依存はないのでネットワークなしで完走する。

### 最短の流れ (Head + mini PromQL)

```go
h := tsdb.New()
defer h.Close()

ls, err := labels.New(
    labels.Label{Name: "__name__", Value: "http_requests_total"},
    labels.Label{Name: "job", Value: "api"},
)
if err != nil {
    return err
}
for i := 0; i < 100; i++ {
    if err := h.Append(ls, int64(i)*15000, float64(i)*3); err != nil {
        return err
    }
}

expr, err := promql.Parse(`sum(rate(http_requests_total[5m]))`)
if err != nil {
    return err
}
v, err := promql.EvaluateExpr(expr, h, 99*15000) // v は Vector または Scalar
```

### exposition body の取り込み

```go
res, err := expfmt.Parse(strings.NewReader(body)) // res.Samples / res.Metadata
if err != nil {
    return err
}
samples := make([]tsdb.Sample, len(res.Samples))
for i, s := range res.Samples {
    samples[i] = tsdb.Sample{Metric: s.Metric, Value: s.Value, Timestamp: s.Timestamp}
}
if err := h.AppendSamples(samples, nowMs); err != nil {
    return err
}
```

### WAL 付き Head と replay

```go
var buf bytes.Buffer
h := tsdb.New().SetWAL(wal.NewWriter(&buf))
// ... Append ...
_ = h.Close()

r := tsdb.New()
if err := r.Replay(bytes.NewReader(buf.Bytes())); err != nil {
    return err // 打ち切り末尾は err にならず replay される
}
```

### その他の API メモ

- マッチャ regexp は自動で anchor (`^(?:...)$`) される。
- `labels.Labels.String()` は Prometheus 形式 (`{__name__="up", job="node"}`)。
- `expfmt` は `NaN`/`+Inf`/`-Inf` を受付・解釈する。

## 制限 (要約)

- **プロセス内 in-memory のみ**。ディスク永続化は WAL の replay まで (ブロック読み出し・
  ディスク上の index・compaction は未実装)。
- mini PromQL は**サブセット**。関数は `rate` のみ、集約は sum/avg/min/max/count、
  二項演算は一対一マッチングのみ (on/ignoring/group_left 等は非対応)。
- **scrape ループは未実装** (元スコープにあったが中断時に持ち越されなかった)。
  HTTP 取得・周期実行のループは本モジュールの外に用意する想定。`expfmt` +
  `tsdb.AppendSamples` までがデータ経路。
- `internal/promql/eval.go` に専用の単体テストがない (parser 側は網羅)。

詳細な実装範囲・非目標・設計判断 (XOR チャンク符号・WAL ページ形式・mini PromQL の
サブセット) は `SPEC.md`、現状は `STATUS.md` を参照。

## 開発方法

- 新規パッケージは `internal/` 配下。公開 API は当面 internal のみ。
- テストは標準 `testing` のみ。WAL はランダム打ち切りからの回復テスト
  (`TestRandomRecovery`) を含む。
- コミット前に `gofmt`・`go vet ./...`・`go test ./...` を通すこと。
