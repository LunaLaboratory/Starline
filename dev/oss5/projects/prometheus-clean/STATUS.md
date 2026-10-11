# STATUS — prometheus-clean

最終更新: 2026/10/11 (作業エージェント OTL-PRO-B1-completion)

## 現在の状態

| 検査 | 結果 |
|---|---|
| `go build ./...` | 通過 |
| `go vet ./...` | 通過 |
| `go test ./...` | 全 package 通過 |
| `gofmt -l .` | 指摘なし |

検証環境: Windows 11 / Go 1.27.0 (go1.27.0 windows/amd64)。コード変更は行っていない
(本タスクはドキュメント整備のみ。build/test は作業開始時点で全通過していた)。

## 成果物

| 種別 | 内訳 |
|---|---|
| Go ファイル | 20 (うち `_test.go` 8) |
| `go.mod` | 1 (外部依存ゼロ) |
| ドキュメント | README / SPEC / STATUS / CHANGELOG / LICENSE |

テスト関数数: 55 (chunk 12・wal 10・tsdb 8・index 8・labels 7・promql 6・expfmt 4)。

パッケージ別:

| package | 役割 | テスト |
|---|---|---|
| `internal/labels` | Labels・Matcher・FNV-1a hash | `labels_test.go` |
| `internal/index` | 逆引き索引・Select 交差・再検証 | `index_test.go` |
| `internal/chunk` | XOR チャンク符号 (Encoder/Decoder) | `xor_test.go` |
| `internal/wal` | WAL-lite (page・CRC・回復) | `wal_test.go`・`helper_test.go` |
| `internal/tsdb` | Head・chunk rollover・WAL・Replay | `tsdb_test.go` |
| `internal/promql` | lexer/parser/evaluator | `parser_test.go` (**eval は未カバー**) |
| `internal/expfmt` | exposition format パーサ | `expfmt_test.go` |

## 既知の制限

- **scrape ループ骨格 (httptest) が未実装**。元スコープにあったが中断時に持ち越されず。
  データ経路 (`expfmt.Parse` -> `tsdb.Head.AppendSamples`) は利用可能。
- `internal/promql/eval.go` に単体テストがない。
- 全 API が `internal/` 配備のため、モジュール外からの import は不可。
- hash ベースのグループ化/マッチングは衝突を許容 (学習用途のため)。

## 次の一手

- PRO-S1 (sectest) タスクで本モジュールの検証。
- scrape ループ (`internal/scrape`、httptest によるテスト) を別タスクで実装するか、
  Supervisor がスコープ外と判断するなら SPEC.md の非目標に確定させる。
- `eval_test.go` を追加し evaluator をカバーする。
