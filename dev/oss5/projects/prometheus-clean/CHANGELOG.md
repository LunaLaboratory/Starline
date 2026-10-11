# CHANGELOG — prometheus-clean

本プロジェクトの変更履歴。形式は Keep a Changelog に準拠し、SemVer で管理する。

## [0.1.0] - 2026-10-11

プロジェクト初回リリース。Labels+Matcher・インメモリ索引・XOR チャンク符号・
WAL-lite・mini PromQL・exposition format パーサを Go 標準ライブラリのみで実装。

### Added

- `internal/labels`: ソート済み不変 label 集合・FNV-1a hash・4 種 Matcher
  (`=`/`!=`/`=~`/`!~`、regexp は自動 anchor)。
- `internal/index`: name->value->seriesID の逆引き索引。最小集合からの交差と
  matchers による再検証。未存在 label のセマンティクス (`=""` は実在のみ)
  を含む `Select`。
- `internal/chunk`: 独自定義の XOR チャンク符号。count ヘッダ (unsigned varint)・
  delta-of-delta + zigzag varint の timestamp・Gorilla 風 XOR 値 (1bit 同一 /
  2bit 再利用・2bit 新規ウィンドウ)。`Encode`/`Decode`/`Encoder`/`Decoder` と
  破損バッファの `ErrCorrupt`。
- `internal/wal`: 32KiB 固定ページ ("PCW1" magic + sequence)・record
  (type + varint length + payload + CRC32 IEEE)・ページ跨ぎなし・
  破損末尾打ち切り回復 (full page の破損はエラー)。
- `internal/tsdb`: Head (chunk rollover 120 サンプル・順序外拒否・同時刻許可)・
  WAL 連携・`Replay` (打ち切り末尾許容)・`AppendSamples`・`Select`・`Delete`。
- `internal/promql`: mini PromQL。lexer・parser (セレクタ・matcher・duration・
  rate・sum/avg/min/max/count の by/without・四則と優先順位・単項マイナス)・
  evaluator (instant vector・lookback 5m・counter reset 処理・一対一ベクトル
  マッチング・vector/scalar・scalar/scalar)。
- `internal/expfmt`: text exposition format パーサ (HELP/TYPE metadata・
  label エスケープ・特殊 float・行番号付きエラー)。
- README.md・SPEC.md・STATUS.md・CHANGELOG.md・LICENSE (Apache-2.0)。

### Notes

- 元スコープに含まれていた scrape ループ骨格 (httptest) は未実装。詳細は
  SPEC.md「非目標」および STATUS.md「既知の制限」を参照。
