# SPEC — prometheus-clean の実装仕様

正とする仕様: Prometheus の公開ドキュメント (data model・PromQL・text exposition
format・TSDB storage format の記述)。上流コードは参照・コピーともに一切行っていない。
「Gorilla 風」という表現は方式の類似を示すだけで、本プロジェクトのチャンク形式は独自定義。

## 1. 実装範囲

### 1.1 Labels + Matcher (`internal/labels`)

- `Labels` は name ソート済み・重複なしの不変集合。`New` は重複名・空名を拒否。
- `Hash` は FNV-1a 64bit (正規形のバイト列。名前に出現し得ない 0xff/0xfe を区切りに使用)。
- 4 種 Matcher: `=` `!=` `=~` `!~`。regexp は `^(?:...)$` で anchor。空名・不正 regexp はエラー。

### 1.2 インメモリ索引 (`internal/index`)

- `postings[name][value] = {seriesID...}` の逆引き。id は 1 始まりの連番。
- `Select`: 各 matcher から候補集合を作り、最小集合から交差、最後に全 matcher で再検証
  (posting list は filter であって answer ではない)。
  - `=` はその value の posting、`!=` は All から除外、`=~`/`!~` はその name の value を走査。
  - 未存在 label は空文字列扱い。ただし `=""` は label が実在するものだけにマッチ。
- `Add` は同一 label 集合に同じ id を返す (冓等)。`Delete` は posting を清掃。

### 1.3 XOR チャンク符号 (`internal/chunk`)

形式 (本プロジェクト独自定義、LSB-first ビットパック):

```
[chunk header]  サンプル数 (unsigned varint, base128)
[timestamp]     先頭 = uvarint。以降 = delta-of-delta の zigzag varint
[value]         先頭 = 64 bit そのまま。以降は制御ビット方式:
                  0        -> 直前の値と同一 (XOR = 0)
                  10       -> 直前の (lz,tz) ウィンドウを再利用し有意桁のみ
                  11       -> 新ウィンドウ: lz(6bit) + 有意桁数(7bit) + 有意桁
```

- 1 チャンク最大 120 サンプル (`tsdb.MaxSamplesPerChunk`) で rollover。
- `Decode` は count ヘッダで停止するので、payload が byte 境界で終わってもよい。
- 異常バッファ (切れたバッファ・不正なウィンドウ再利用・lz+length>64) は `ErrCorrupt`。
- round-trip が correctness の契約: 既知系列・特殊値 (NaN/±Inf)・乱数・
  同時刻タイムスタンプ・圧縮率・切り詰めバッファの拒否を検証。

### 1.4 WAL-lite (`internal/wal`)

ページ形式:

```
[page]  magic "PCW1" (4B) + page sequence (4B, BE) + records...
[record] type(1B) + length(uvarint) + payload + crc32(IEEE, 4B BE over type+length+payload)
```

- PageSize = 32KiB。record は page を跨がない。page 末尾の余りは 0 padding (type 0)。
- 種別: 1 sample・2 series・3 checkpoint・4 delete。
- MaxPayloadSize = PageSize - 8 - 6 - 4。
- 回復規則: ファイル末尾の短い page・半分書かれた record は**正常終了** (切り詰め)。
  full page 中の magic/sequence 不正・CRC 不一致は**エラー** (破損として報告)。
- Writer は Close で最終 page を flush。Close 後の Log はエラー。Reader は sequence の
  飛びを検出する。

### 1.5 Head (`internal/tsdb`)

- Append: series 単位に chunk へ符号化。WAL があれば先に `RecordSeries`/`RecordSample` を書く。
- 順序外 (同 series で過去タイムスタンプ) は `ErrOutOfOrder`。同時刻は許可。
- `AppendSamples` は scrape body を一括投入 (sample の Timestamp が 0 なら一括 ts を使用)。
- `Replay` は WAL を読み直して適用。打ち切り末尾は想定内 (そこまでは適用、以降は破棄)。
  replay 中の順序外 sample は無視 (replay は失敗しない)。
- `Close` は各 series の未 flush chunk を確定し WAL を閉じる。

### 1.6 mini PromQL (`internal/promql`)

サブセットの定義:

- セレクタ: `name{matchers}`・`{matchers}`・`name[window]`。name は `__name__` matcher に
  変換され、 braces 内の `__name__` と name の二重指定はエラー。
- duration: ms/s/m/h/d/w と複合 (`1h30m`)。number: 整数・小数・指数。
- 関数: `rate(x[window])` のみ (引数 1 個・range selector 必須)。
- 集約: `sum`/`avg`/`min`/`max`/`count`。`by`/`without` 指定。
  `sum by (job) (up)` と `sum(by (job) up)` の両形を受付。
- 二項: `+ - * /`。`* /` が `+ -` より強い・左結合・括弧・単項マイナス (`0 - x` に展開)。
- 評価: instant vector は lookback (既定 5m) 内の最新 sample (未来 sample は無視)。
  `rate` は counter 増加 / 秒 (reset 偵知: 負 delta はその値を使用)。window 内 2 点未満は
  結果なし。関数結果から `__name__` は drop。vector/vector は label hash (空値除去後) の
  一対一マッチング。vector/scalar・scalar/scalar も対応。集約結果は metric hash 順。
- 値は Vector と Scalar のみ。range vector・matrix・string は値にならない。

### 1.7 exposition format (`internal/expfmt`)

- `# HELP` / `# TYPE` を metadata として収集 (その他コメントは無視)。
- sample 行: `name{labels} value [timestamp_ms]`。label value のエスケープ
  (`\\` `\"` `\n` `\t`) を解釈。`__name__` を含む label 集合を構成。
- 特殊 float (`NaN`/`+Inf`/`-Inf`) を受付。不正行は行番号付きエラー。

## 2. 非目標

- `rate` 以外の関数 (increase/irate/histogram_quantile/deriv/...)、subquery、
  `@`/offset 修飾子、`on`/`ignoring`/`group_left`/`group_right`/`bool` 修飾子。
- staleness 処理・lookback delta 特別扱い (Prometheus の extrapolation 相当)。
- ディスクブロック形式・compaction・retention・remote read/write・ exemplar・
  native histogram・metadata API・recording rule・alerting。
- scrape ループ (HTTP 取得・周期実行・service discovery・relabeling・TLS) — 元スコープに
  あったが中断時に持ち越されず未実装。データ経路 (expfmt -> AppendSamples) まで。

## 3. 設計判断

1. **XOR チャンクは独自形式**: Gorilla/TSDB の *方式* (delta-of-delta + XOR + 制御ビット)
   を参考に、ビット配置・ヘッダ・ウィンドウ符号は独自に設計。count ヘッダを置くことで
   payload が byte 境界で終わる decoder を単純化した。制御は 1bit (同一)・2bit
   (10 再利用・11 新規)・新規時は lz 6bit + 有意桁数 7bit。
2. **WAL は 32KB 固定ページ**: record をページ境界で分断しないことで、page 単位の
    torn write を「末尾切り詰め」として安全に回復できる。CRC は record 単位 (type+
   length+payload)。full page の破損だけをエラーにし、末尾の損傷は正常終了にする。
3. **posting は filter・answer は matchers**: `Select` は交差後に必ず全 matcher で
   再検証する。これにより regexp のアンカー意味論や未存在 label の扱いを索引に
   二重実装せずに済む。
4. **hash でグループ化**: aggregation の group key も vector matching の key も
   label 集合の FNV-1a hash。衝突は理論上あり得るが、本モジュールは学習・評価用途のため
   許容 (実運用では full comparison が必要)。
5. **評価は単一時点**: instant vector のみ。PromQL の range vector 評価 (matrix) は
   本サブセットの外。`rate` は実際の時間幅で除算する (上流の extrapolation は行わない)。
6. **internal のみ**: 全 API を `internal/` に置き、モジュール外からの利用を想定しない。

## 4. 既知の制限・元スコープからの差分

- **scrape ループ骨格 (httptest) が未実装**。元スコープに含まれていたが、中断時に
  コードが持ち越されなかった。必要なら `internal/scrape` (Loop + httptest テスト) を
  別タスクで追加する。
- `internal/promql/eval.go` に専用の単体テストがない (parser 側は網羅)。eval の
  検証は手動。別タスクで eval_test.go の追加を推奨。
- lexer/AST にも単独テストファイルはない (parser_test が一部を間接カバー)。
