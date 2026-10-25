# PRO-A1 Prometheus 解析・分析・リバースエンジニアリング・評価
- カテゴリ: A
- 対象: prometheus@3.14.0-dev / commit 2213c3c192574b8a339acd336ea6385974a7567b (origin/main) / https://github.com/prometheus/prometheus
- 実施日: 2026/10/11
- 実行者: asagiri-subagent (PRO-A1)
- clone: `git clone --depth 1`・branch `main` (shallow)・HEAD `2213c3c192574b8a339acd336ea6385974a7567b`・clone日時 2026/10/10 09:12 (JST)。commit は 2026-10-09T09:36:32Z の merge commit (親2件、author: Julien / roidelapluie、committer: GitHub)。`VERSION`=3.14.0・`CHANGELOG.md` 先頭は `## main / unreleased` (3.14.0 は 2026-08-17 リリース) なので **3.14.0 リリース後の開発スナップショット**。`go 1.26.7`

## 要約 (3行以内)
- Prometheus は Apache-2.0 の単一バイナリ構成メトリクスサーバ。`cmd/prometheus/main.go` (2271 行) が全コンポーネントを手配し、discovery → scrape → fanout storage (TSDB + remote write) → web API の流れは oklog/run のグループで起動される。
- TSDB は head (インメモリ + mmap chunks) が 2h ごとにブロックへ compact され、WAL (128MB セグメント・CRC32 Castagnoli・snappy/zstd) と WBL (out-of-order 用) で永続化。Postings ベースの inverted index + Gorilla XOR/histogram チャンク符号化。コンパクションは `ExponentialBlockRanges(2h, 10, 3)` = 2h, 6h, 18h, 2d, 6d, 18d, 54d, 162d, 486d, 1458d。
- PromQL は goyacc 生成 parser + AST + PreprocessExpr + tree-walking evaluator (`promql/engine.go` 4516 行) という構成で、独立した planner パッケージは存在しない。拡張点は storage インターフェース・SD 登録・compactor/populator・rules のコントローラ差し替え・UI ルーティングの 5 系統。

## 1. ライセンス
- ルート `LICENSE` を実読。1 行目 `Apache License`、2 行目 `Version 2.0, January 2004`、以降 1〜9 条 + APPENDIX。**SPDX ID: `Apache-2.0`**。
- 全 Go ソースに同じ Apache-2.0 ヘッダ (Copyright The Prometheus Authors)。`NOTICE` が SoundCloud 著作 (2012-2015) と同梱 JS ライブラリ (Bootstrap・jQuery・moment.js・mustache.js・Rickshaw 等、MIT) を列挙。npm パッケージの license 一覧はビルド時に埋め込み `/assets/third-party-licenses.txt` として配布 (NOTICE 記載)。
- `SECURITY-INSIGHTS.yml` の `header.license` は `https://github.com/prometheus/prometheus/blob/main/LICENSE` を参照。copyleft 条項なし・商業利用・改変・再配布すべて可 (NOTICE 維持条件あり)。

## 2. モジュール構成
- Go module `github.com/prometheus/prometheus` / `go 1.26.7` (go.mod:1-3)。直接 require **109**・間接 **140** (合計 249 require 行)。`go.work` は 5 モジュール (ルート / `compliance` / `documentation/examples/remote_storage` / `internal/tools` / `web/ui/mantine-ui/src/promql/tools`)。
- Go ファイル **736** (テスト 282)・総行数 **351,173 行** (非テスト 155,276 / テスト 195,897)。

### 2.1 トップレベル (Go ファイル数)
| パス | ファイル | 役割 |
|---|---|---|
| `cmd/prometheus` | 11 | サーバ本体の main (2271 行の `main()` が 376-1660 行)。kingpin フラグ定義 + 全コンポーネント配線 |
| `cmd/promtool` | 20 | 補助 CLI (check/query/debug/push/test/tsdb/analyze) |
| `config` | 6 | YAML 設定モデル + 検証 (`config.go` 1818 行) |
| `discovery` | 約 290 (28 機構) | サービスディスカバリ (manager/registry/refresh + プロバイダ) |
| `model` | 約 54 | labels (18)・histogram (9)・textparse (16)・relabel (2)・metadata・exemplar・timestamp・value・rulefmt |
| `notifier` | 11 | Alertmanager 通知 (queue/retry/SD) |
| `plugins` | 27 | SD を build tag で取捨選択する登録ファイル群 |
| `promql` (+`parser`) | 20+15 | クエリエンジンと PromQL parser |
| `prompb` | 4+ | remote read/write 用 protobuf 型 (v1/v2, OTLP translator は `storage/remote/otlptranslator`) |
| `rules` | 12 | alerting/recording ルール管理 |
| `scrape` | 12 | スクレイプループ・ターゲット・プール |
| `storage` (+`remote` 29) | 20+29 | storage インターフェース・fanout・remote read/write・OTLP receiver |
| `template` | 3 | 通知/コンソールテンプレート |
| `tracing` | 2 | OTLP トレース配送 |
| `tsdb` | 41 + サブ 100+ | TSDB (`agent`, `chunkenc` 24, `chunks` 11, `compression`, `encoding`, `fileutil` 32, `index` 6, `record` 5, `tombstones` 2, `tsdbutil` 6, `wlog` 9) |
| `util` | 約 130 (小パッケージ群) | ログ・HTTP・testutil・treecache・compression・stats 等 |
| `web` (+`api/v1` 24) | 4+24 | HTTP ルータ・v1 API・openapi・search |
| `web/ui` | TS/React | `mantine-ui` (React 19 + Mantine + Redux + TanStack Query + CodeMirror + uPlot) と `react-app` (旧 UI・`--enable-feature=old-ui`)、`module/` に PromQL の TS parser/linter を npm ワークスペースとして同梱 |
| `documentation/examples` | — | custom-sd adapter・remote_storage adapter の実装サンプル |
| `compliance` | 1 (独立 go.mod) | remote write プロトコル準拠テスト |

### 2.2 規模の大きいファイル (行数)
`promql/engine.go` 4516・`promql/functions.go` 2749・`tsdb/head.go` 2991・`tsdb/db.go` 2593・`promql/parser/generated_parser.y.go` 2487 (`.y` は 59042 バイト)・`storage/remote/queue_manager.go` 2125・`tsdb/head_append.go` 2114・`tsdb/compact.go` (約 1000)・`web/api/v1/api.go` 2170・`config/config.go` 1818・`rules/manager.go` (約 700)・`scrape/scrape.go` 2255・`model/histogram/float_histogram.go` 2172・`tsdb/head_wal.go` 1924・`tsdb/index/index.go` (約 1300)。テストが全体の 56% を占め、TSDB (`db_test.go` 11332 行・`head_test.go` 9934 行) と PromQL (`engine_test.go` 5045・`parse_test.go` 6561) に検証資産が集中。

## 3. 中核コンポーネントのリバースエンジニアリング

### 3.0 全体フロー (server モード)
`main()` (cmd/prometheus/main.go:376) の配線:
1. フラグ解析 (kingpin) → config 読み込み (`--config.file`) → ロガー/`features` 初期化 (main.go:934-945)。
2. `localStorage = &readyStorage{}` / `remoteStorage = remote.NewStorage(...)` / `fanoutStorage = storage.NewFanout(...)` (main.go:948-951)。localStorage は `tsdb.DB` がまだ無い期間は not-ready appender を返す (main.go:1946-2001)。
3. `notifier.NewManager` (main.go:959) → `discovery.NewManager` ×2 (scrape 用・notify 用、main.go:983/990) → `scrape.NewManager(&cfg.scrape, ..., fanoutStorage, ...)` (main.go:995) → `tracing.NewManager` (1009) → (server モードのみ) `promql.NewActiveQueryTracker` + `promql.NewEngine` + `rules.NewManager` (1015-1044)。
4. `web.New` (1108) と API v1 の取り付け → `reloadConfig` で config reloader 群を `oklog/run.Group` の actor として登録 (main.go:1272 以降の `g.Add`)。
5. agent モード (`--agent`) では TSDB の代わりに `tsdb/agent` (WAL のみ・remote write 前提) を使い、PromQL エンジンと rules は起動しない (main.go:1014 の分岐)。

### 3.1 scrape ループ (discovery → target → scrape → storage)
フロー: `discovery.Manager` → `SyncCh()` → `scrape.Manager.Run(tsets)` → ジョブ別 `scrapePool` → target 別 `scrapeLoop` → HTTP GET → パース → appender。

- **discovery**: `Manager.ApplyConfig(cfg map[string]Configs)` (discovery/manager.go:234) が `poolKey{setName, provider}` で `Provider` を生成・再利用し、provider ごとに goroutine (`startProvider` manager.go:352 / `updater` 383 / `sender` 413) を回す。`sender` は target group の変更を `SyncCh` にまとめて流す。`refresh.Discovery` (discovery/refresh/refresh.go:38) は HTTP 系 SD の周期ポーリング枠 (`Run`/`refresh`)。
- **scrape.Manager**: `reload` (scrape/manager.go:283) でジョブ単位の `scrapePool` を作り直し、`updateTsets` (358) で target group を差分適用。`ApplyConfig` (365) が scrape config の検証とハッシュ比較を行い、変更ジョブのみ reload。
- **target 生成と relabel**: `Target` (scrape/target.go:63) は `DiscoveredLabels` / `Labels` (relabel 後) / `tgLabels` を持つ。relabel 設定は discovery 側 (`__meta_*` → `__address__` 等) で適用され、`scrape.go:650` の `mutateSampleLabels` が honor_labels/metric_relabel を適用。`resolveConflictingExposedLabels` (scrape.go:682) が `honor_labels: false` 時の名前衝突を解消。
- **scrapePool.Sync/targets**: `Sync` (scrape.go:485) は target 集合の追加・削除、offset/hash 変更、limit 超過 (`target_limit`・`label_limit`) の dropped target 管理を行う。scrape 設定の再読込は `reload` (316)・`restartLoops` (355)・`reusableCache` (2425) でキャッシュ再利用を判定。
- **scrapeLoop.run** (scrape.go:1404): `time.NewTicker(interval)`、初回は `getScrapeOffset` (1396) でジッタ/オフセット待機。`AlignScrapeTimestamps` 有効時は `tolerance = min(interval/100, ScrapeTimestampTolerance)` で刻み時刻へ寄せる (scrape.go:1450-1462、実験フラグ)。
- **scrapeAndReport** (scrape.go:1487): 周期の中心。`sl.appender()` (1474) で appender を 1 本取得し、`defer` で `Commit()` と `sl.report(...)` (2291) を実行。`sl.scraper.scrape(scrapeCtx)` (scrape.go:824) が `targetScraper` の HTTP GET。`acceptHeader` (794) は `scrape_protocols` の順序 (PrometheusText0.0.4→PrometheusText1.0.0→OpenMetricsText0.0.1→OpenMetricsText1.0.0→PrometheusProtobuf) と escaping scheme から Accept を組み立て、`acceptEncodingHeader` (812) は gzip/snappy/zstd を決める。`readResponse` (844) がストリーム読み取り・伸長・content-type 判定。
- **パースと append**: `scrapeLoopAppender.append` (scrape.go:1779) が content-type ごとに textparse (exposition 0.0.4/1.0.0) か openmetrics2 parse か protobuf decode に分岐。series は `scrapeCache` (scrape.go:1005) の metric → `storage.SeriesRef` キャッシュで再 lookup を回避し、`appenderWithLimits` (711) が sample_limit / bucket_limit を強制。OOO・stale marker・exemplar・metadata (`UpdateMetadata`)・ST zero sample もここで処理。
- **staleness**: `endOfRunStaleness` (scrape.go:1663) は停止時に最終スクレイプの stale marker を追加し、`disableEndOfRunStalenessMarkers` (1738) で無効化もできる。`reportStale` (2331) はシャットダウン時の up=0 報告。
- **storage 投入**: fanout (`storage/fanout.go`) が local TSDB appender と remote write queue manager (`storage/remote/queue_manager.go:731` の `Append`) に同時配布。`AppenderV2` (`storage/interface_append.go`) は開始タイムスタンプ (ST) 付き append で、scrape は `appendableV2` が在れば V2 を使う (scrape.go:1475)。

### 3.2 Prometheus TSDB (深掘り)
永続化レイアウト (`tsdb.Open` → `open` db.go:1001): `<data>/` に `wal/`・`wbl/` (out-of-order 用 WAL)・`chunks_head/` (mmap された head chunk)・`<ULID>/` (ブロック)・`lock`。

#### head ブロック
- `Head` (tsdb/head.go:71) = stripe 化された `stripeSeries` (head.go:2461、ストライプ数 `DefaultStripeSize = 1<<14`) + `seriesHashmap` + 統計。`memSeries` (head.go:2980) はラベル集合、`storage.SeriesRef` (chunks.HeadSeriesRef)、head chunk の linked list (`memChunk` head.go:3267)、OOO chunk (`oooHeadChunk` 3320)、exemplar、metadata を持つ。
- append 経路は 2 系統。v1 `headAppender` (tsdb/head_append.go:434: `Append`/`AppendExemplar`/`AppendHistogram`/`AppendHistogramSTZeroSample`/`AppendSTZeroSample`/`UpdateMetadata`) と v2 `headAppenderV2` (tsdb/head_append_v2.go:121)。v2 は `storage.AOptions` で開始タイムスタンプを扱う。commit 時 (`Commit` head_append.go:1771) にサンプル/ヒストグラム/メタデータを record バッファへ写し、`log` (1118) で WAL にまとめ書き。`memSeries.append` (1906)、`appendHistogram` (1931)、`appendFloatHistogram` (1986)、`insert` (1869) がチャンク切り出し (`cutNewHeadChunk` 2193) と OOO 判定 (`appendable` 694) を実行。
- chunk の境界: `cutNewHeadChunk` は `SamplesPerChunk = 120` (`DefaultSamplesPerChunk`) 到達または時間範囲 (`chunkRange = 2h`) 超過。ヒストグラムチャンクは `computeChunkEndTime` (head_append.go:2185) が「現在の詰まり具合 (ratioToFull) から満杯時刻を推定」して次のカット時刻 `s.nextAt` を決める (head_append.go:2160-2161。
- **mmap**: `chunks.ChunkDiskMapper` (tsdb/chunks/head_chunks.go、magic `0x0130BC91`・format V1) が満杯になった head chunk を `chunks_head/` に書き出して mmap し、`memSeries.mmapChunks` (head_append.go:2271)・`mmapHeadChunks` (head.go:2312) がリフト。クエリは `headChunkReader.ChunkOrIterable` (head_read.go:589) と `safeHeadChunk` (762) で安全に読む。壊れた mmap chunk は `removeCorruptedMmappedChunks` (head.go:1111) で切離し。
- **truncate / GC**: `truncate` (head.go:1258) → `truncateMemory` (1275) が mint より古いサンプル・チャンク・series を解放し、`truncateWAL` (1693) が WAL 側も切る。`gc` (head.go:2046)・`stripeSeries.gc` (2511) は stale series と GC'd chunk を掃除。`Head.Close` (2211) は WAL checkpoint を作って終了 (`memory-snapshot-on-shutdown` feature flag でインメモリスナップショットも)。
- **WAL replay**: `Head.Init` (head.go:746) が系列/サンプル/tombstone/exemplar/mmap marker 別に復元。進行状況は `WALReplayStatus` (head.go:722) → `/api/v1/status/walreplay`。

#### WAL / WBL
- `tsdb/wlog/wlog.go`: `DefaultSegmentSize = 128MB`・`pageSize = 32KB`・`recordHeaderSize = 7`。セグメント名は `SegmentName` (wlog.go:508) の 8 桁 0 埋め。CRC32 は Castagnoli テーブル (wlog.go:50)。`Log` (657) → `log` (675) がページング・`fsync`・セグメント切替 (`NextSegment` 514) を担当。`Repair` (400) は破損セグメントの修復/切捨て。
- record 型 (`tsdb/record/record.go:38`): Series=1・Samples=2・Tombstones=3・Exemplars=4・MmapMarkers=5・Metadata=6・HistogramSamples=7・FloatHistogramSamples=8・CustomBucketsHistogramSamples=9・CustomBucketsFloatHistogramSamples=10。
- 圧縮は `--storage.tsdb.wal-compression` (既定 true・type snappy 既定、zstd 選択可、cmd/prometheus/main.go:531-535)、agent 側も同様 (main.go:561-567)。
- WBL (`wbl/`) は OOO チャンクの mmap マーカーを書き出すもう一方の WAL。

#### ブロック・compaction・retention
- ブロック = ULID ディレクトリ (`Block` block.go:329) に `chunks/`・`index`・`meta.json`・`tombstones`。`BlockMeta` (block.go:164) は compaction 情報 (level・sources・parents)・stats・OOO フラグを持つ。
- `LeveledCompactor` (compact.go:80)。`Plan` (255) → `plan` (285) → `planClass` (350) → `selectDirs` (403) / `selectOverlappingDirs` (442) / `splitByRange` (471) で「同じ range class で同時に compact 可能なグループ」を作る。`Compact` (584) → `CompactWithBlockPopulator` (588) → `write` (760) が postings 全巡回で vertical merge (`DefaultBlockPopulator.PopulateBlock` 895) し、chunk を `instrumentedChunkWriter` (742) で書き出す。
- 既定の range class は `ExponentialBlockRanges(MinBlockDuration=2h, steps=10, stepSize=3)` (db.go:990) = **2h, 6h, 18h, 2d, 6d, 18d, 54d, 162d, 486d, 1458d**。`--storage.tsdb.max-block-duration` 未指定なら retention の 10% (main.go:502-504)。
- head compaction は `DB.Compact` (db.go:1554) → `compactHead` (1782) → `compactHeadViewLocked` (1833) が `RangeHead` (head.go:1857) を作って書き出し。`CompactStaleHead` (1887)・`CompactSelectedSeries` (1961)・`CompactOOOHead` (1664)・`compactOOO` (1736) が特殊系。`CompactionDelay` / `delayed-compaction` feature flag と `exludeBlocksPendingUpload` (main.go:2271) は外部アップロード (Thanos shipper 等) 連携。
- retention: `deletableBlocks` (db.go:2255)・`BeyondTimeRetention` (2290)・`BeyondSizeRetention` (2314)。設定は `storage.tsdb.retention.time` / `.size` (config TSDBRetentionConfig config.go:1125、CLI フラグは非推奨)。既定 15 日 (`RetentionDuration` db.go:86)。削除はトゥームストーン経由で `deleteBlocks` (2359)。
- `DB.run` (db.go:1289) は `compactc` シグナルで compact・GC・reload を回すバックグラウンドループ。`DisableCompactions`/`EnableCompactions` (2558/2567)、`Snapshot` (2586)、`CleanTombstones` (2839)、`Delete` (2813) が運用 API の実体。

#### クエリパス
- `DB.Querier(mint, maxt)` (db.go:2626): 重なるブロック群 + `NewRangeHead` で head を `BlockReader` 化し、OOO と重なる場合は `NewHeadAndOOOQuerier` (2684) で包む。全 querier を `storage.NewMergeQuerier(..., storage.ChainedSeriesMerge)` (2699) で統合。truncation 競合時は `IsQuerierCollidingWithTruncation` (head.go:1578) で取り直す。
- matcher → postings: `PostingsForMatchers` (querier.go:276) → `postingsForMatcher` (424) / `inversePostingsForMatcher` (445)。`__name__`・等値・正規表現・非等値を index の postings に落とす。
- series 読み出し: `blockBaseSeriesSet` (querier.go:572) → `populateWithDelGenericSeriesIterator` (688) が chunk metas を辿り `DeletedIterator` (1285) で tombstone 区間を除去。head 側は `headIndexReader.Series` (head_read.go:194) + `appendSeriesChunks` (360) で OOO/ISO 状態を見ながら chunk を供給。
- head 読みの独立性: `isolation.go` / `ooo_isolation.go` が append-ID watermark (`hasAppendIDAbove` head.go:1370) で「クエリ開始時点でコミット済みのデータ」を保証する。

#### チャンク符号化 (`tsdb/chunkenc`)
- `xor.go` (Gorilla XOR・既定 `EncXOR`、cmd/prometheus/main.go:409)、`xor2.go` (`xor2-encoding` feature flag・開始タイムスタンプ付き)、`histogram.go` + `float_histogram.go` + `histogram_meta.go` + `float_histogram_st.go` + `histogram_st.go` (native histograms、custom buckets、ST 対応)、`varbit.go`・`bstream.go`。`chunkenc.Pool` (chunk.go) でチャンクの使い回し。

#### index (`tsdb/index/index.go`・`tsdb/docs/format/index.md`)
- フォーマット: magic `0xBAAAD700` + version (v1=1/v2=2) + TOC。TOC 配下に symbol table・series・label index・postings・label offset table・postings offset table。series エントリはラベル集合 (varint エンコード) + chunk meta 列。postings は series ref の差分符号化。`labelValuesWithMatchers` (querier.go:474)・`labelNamesWithMatchers` (551) がこれを引く。

#### tombstones / exemplars / OOO
- `tombstones/` (削除区間)、`tsdb/exemplar.go` (`--storage.tsdb.exemplars` 有効時、上限 100000)。`tsdb/ooo_head.go`・`ooo_head_read.go` が out-of-order 取り込み (既定 window 5m・`OutOfOrderCapMax = 32` サンプル/chunk、head.go:250)。

### 3.3 PromQL エンジン (深掘り)
parser → AST → planner → executor の 4 段のうち、**planner は独立コンポーネントとして存在しない**。parser (yacc) + AST + 事前最適化 (preprocess) + tree-walking interpreter (evaluator) という構造。

1. **字句解析・構文解析**: `promql/parser/lex.go` (ハンドライタレータ) → `promql/parser/generated_parser.y` (goyacc 文法、`GOYACC_VERSION v0.6.0` Makefile:26) → `generated_parser.y.go` (生成物)。`parser.ParseExpr` (parse.go:94) → `checkAST` (parse.go:736) が型チェックとセマンティック検証を行う。エラーは `ParseErr`/`ParseErrors` (parse.go:239) で位置Range付き。`prettier.go` (Pretty 印字制約)・`printer.go` ( AST → 文字列) は UI の format_query 用。
2. **AST** (`promql/parser/ast.go`): Expr 実装は `AggregateExpr`・`BinaryExpr`・`Call`・`MatrixSelector`・`SubqueryExpr`・`NumberLiteral`・`ParenExpr`・`StringLiteral`・`UnaryExpr`・`VectorSelector`・`StepInvariantExpr`・`DurationExpr` (ast.go:77-239)。`Walk`/`Inspect`/`ChildrenIter` (ast.go:350-402) がトラバーサル。`VectorMatching` (ast.go:309) が on/ignoring/group_left/group_right・fill modifiers (promql-binop-fill-modifiers feature flag) を持つ。
3. **事前処理**: `PreprocessExpr` (engine.go:4615) → `preprocessExprHelper` (4637) が `@`/offset・step-invariant (`foldQueryContextFunctions` 4568、`setOffsetForAtModifier` 4755、`newStepInvariantExpr` 4748) を解決し、`detectHistogramStatsDecoding` (4792) がヒストグラム統計関数の変換を準備。`FindMinMaxTime` (978)・`getTimeRangesForSelector` (1027)・`subqueryTimes` (950) がクエリ時間範囲を算出。
4. **exec** (`engine.go:710`): アクティブクエリ登録 (`queueActive` 792・`ActiveQueryTracker`) → `execEvalStmt` (811) で instant は 1 step の range として実行 (838) → `evaluator.Eval` (1269) → `rangeEval` (1473)/`rangeEvalAgg` (1653) がステップ反復。`EvalNodeHelper` (1291) が labels の使い回しとシグネチャ整合を担当。`populateSeries` (1095)・`checkAndExpandSeriesSet` (1164) が `info()`・series set 展開用にストレージから全 series を取得する。`getLastSubqueryInterval` (1082) がサブクエリのステップを決める。`matrixIterSlice` (2998)・`rangeEvalTimestampFunctionOverVectorSelector` (2740) が最適化パス。`RatioSampler`/`HashRatioSampler` (4845-4923) がヒストグラム ratio のサンプリング。
5. **関数と集計**: `Functions` マップ (parser/functions.go:27、91 エントリ、`Experimental: true` のフラグ付き含む)・集約 14 種 (`generated_parser.y:1116` の AVG/BOTTOMK/COUNT/COUNT_VALUES/GROUP/MAX/MIN/QUANTILE/STDDEV/STDVAR/SUM/TOPK/LIMITK/LIMIT_RATIO)。実装は `promql/functions.go` (2749 行: rate系・_over_time系・histogram_quantile系・time系・label_replace/join・sort系) と `quantile.go` (histogram_quantile の補間アルゴリズム)。`vectorElemBinop` (engine.go:3570) が float/histogram 混在の二項演算を処理。
6. **評価結果型** (`promql/value.go`): `Vector`・`Matrix`・`Scalar`・`String`・`Sample`・`Series` (FPoint/HPoint)。
7. **保護機構**: `MaxSamples` (`--query.max-samples` 既定 50000000)・`Timeout` (`--query.timeout` 既定 2m)・`LookbackDelta` (`--query.lookback-delta` 既定 5m)・`ActiveQueryTracker` (`--query.max-concurrency` 既定 20、`localStoragePath/active_queries` に永続化して再起動時にキル)・`EnablePerStepStats` (`--query.per-step-stats`、promql-per-step-stats feature flag)・`EnableDelayedNameRemoval` (promql-delayed-name-removal)。`NewPrometheusQueryOpts` (engine.go:171) がヘッダ `X-Prometheus-Use-Start-Timestamps` 等を解釈。
8. **テスト/解析補助**: `promql/promqltest` (テストデータ駆動の評価フレームワーク、`cmd/promtool test rules` が利用)。`query_logger.go` が `--query.log-file` 相当のクエリログ。`histogram_stats_iterator.go`・`info.go` が付加機能。

### 3.4 HTTP API (web/)
- ルータ (`web/web.go`): `route.Router`。`/`・`/graph`・`/version`・`/metrics`・`/federate`・`/consoles/*filepath`・`/classic/graph`・`/user/*filepath`・`/-/reload`・`/-/quit` (web.enable-lifecycle でゲート)・`/-/healthy`・`/-/ready`・`/debug/*subpath`・`/api/v1/*` (StripPrefix)・React アセット。TLS/基本認証は `--web.config.file` + exporter-toolkit (`toolkit_web.ServeMultiple` web.go:786)。`netconnlimit.SharedLimitListener` と `conntrack` で接続数制限 (web.go:737-744)。
- **v1 API 登録** (`web/api/v1/api.go:414`): query / query_range / query_exemplars / format_query / parse_query / labels / label/:name/values / series / scrape_pools / scrape_pools/config / targets / targets/metadata / targets/relabel_steps / alertmanagers / metadata / status/config / status/runtimeinfo / status/buildinfo / status/flags / status/tsdb / status/tsdb/blocks / status/self_metrics / features / status/walreplay / notifications / notifications/live (SSE) / read / write / otlp/v1/metrics / alerts / rules / admin/tsdb/delete_series / admin/tsdb/clean_tombstones / admin/tsdb/snapshot / openapi.yaml。`search/metric_names`・`search/label_names`・`search/label_values` は `--enable-feature=search-api` と `--web.search.max-limit` (既定 10000) で提供。
- エージェントモードではクエリ系が `wrapAgent` で 403/501 相当に制限される (api.go:449 の `wrapAgent`)。
- 管理者 API (`/admin/tsdb/*`) は `--web.enable-admin-api` 必須 (web.go:595-598 と main.go:470 のフラグ)。remote write 受信も `--web.enable-remote-write-receiver`、OTLP 受信も `--web.enable-otlp-receiver` が既定無効 (main.go:475-482)。
- openapi は `openapi.go`・`openapi_schemas.go` でコード生成 (`make openapi`、buf 使用)。

### 3.5 設定 (`config/`)
`config.Load` (config.go:75) / `LoadFile` (132)。主要ブロック: `global` (scrape_interval 1m・scrape_timeout 10s・external_labels・query_log_file・metric_name_validation_scheme UTF8 既定)・`scrape_configs` (ScrapeConfig 783: job_name・targets (static_configs)・SD inline (`discovery.Configs` UnmarshalYAML)・relabel_configs・metric_relabel_configs・honor_labels・metrics_path・scheme・params・scrape_protocols・sample_limit・label_limit・body_size_limit・authorization/tls/basic_auth・enable_compression)・`alerting` (AlertingConfig 1292: alertmanagers・alert_relabel_configs)・`remote_write` (RemoteWriteConfig 1501 + QueueConfig 1631: capacity/max_shards/max_samples_per_send/batch_send_deadline/min_backoff/max_backoff + metadata_config + write_relabel_configs)・`remote_read` (1698)・`rule_files`・`storage` (TSDBConfig 1168: retention.time/size・wal_compression・exemplars・out_of_order_time_window)・`tracing` (TracingConfig 1242)・`otlp` (OTLPConfig 1771: promote_resource_attributes・translation_strategy)。`ScrapeConfig.Validate` (920)・`RemoteWriteConfig.Validate` (1568)・`validateAuthConfigs` (1579) が起動時・reload 時の検証。`--config.auto-reload`/`--config.auto-reload-interval` がファイル監視 (fsnotify) reload (main.go:423-427)。

### 3.6 サービスディスカバリ (浅く)
- インターフェース: `Discoverer` (discovery/discovery.go:35) = `Run(ctx, chan<- []*targetgroup.Group)`。`Config` (discovery.go:96) = `Name()` + `NewDiscoverer(DiscovererOptions)` + `NewDiscovererMetrics(...)`。登録は `RegisterConfig` (discovery/registry.go:50) と `registerConfig` (61) の reflect ベース。`UnmarshalYAMLWithInlineConfigs` (113) が YAML の inline ネストを復元。
- 実装 28 機構 (`discovery/install/install.go` の blank import): aws (ec2/ecs/eks/elasticache/kafka/lightsail/rds/opensearch)・azure・consul・digitalocean・dns・eureka・file (`file_sd`)・gce (gce + gce metadata)・hetzner・http (`http_sd`)・ionos・kubernetes (node/service/pod/endpoints/endpointslice/ingress)・linode・marathon・moby (docker/dockerswarm)・nomad・oci・openstack・outscale・ovhcloud・puppetdb・scaleway・stackit・triton・uyuni・vultr・xds (envoy ADS・istio mcp・kuma mcp)・zookeeper。provider は `refresh.Discovery` (周期ポーリング) か watch ベース (k8s informer・consul watch) を使い分ける。
- `targetgroup.Group` (discovery/targetgroup/targetgroup.go) が `[]*targetgroup.LabelSet` + `Source`。`--scrape.discovery-reload-interval` (既定 5s) が target group 更新の throttle (main.go:649-650)。

### 3.7 Alertmanager との関係 (浅く)
- Prometheus に Alertmanager は**埋め込まれていない** (独立プロダクト)。`go.mod` で `github.com/prometheus/alertmanager v0.34.1` は直接依存だが、利用は `notifier/util.go:18` の `api/v2/models` (POST ボディの型) のみ。
- 通知経路: `rules.AlertingRule.Eval` → `rules.SendAlerts(notifierManager, externalURL)` (rules/manager.go:498) → `notifier.Manager.Send` (notifier/manager.go:259) → `alertmanagerSet` → `sendLoop`。エンドポイントは `alertmanagers[].path_prefix` を使った `/api/v2/alerts` (既定、api_version v1/v2 選択可; notifier/alertmanager.go:88)。
- **SD 経由で Alertmanager を発見**: main.go:990 の 2 つ目の `discovery.NewManager` (notify 用) が `alerting.alertmanagers` の各 SD 設定を購読し、`Manager.Run(tsets)` (manager.go:205) で target 更新。`alert_relabel_configs` が適用される。`/api/v1/alertmanagers` で現在の送信先一覧を参照。
- バッチ/再送: `Options.MaxBatchSize` (既定 `DefaultMaxBatchSize`)・キュー満杯時の drop カウント・exponential backoff・HTTP の `Retry-After` 尊重。`--web.max-notifications-subscribers` (main.go:453) が SSE 通知の同時購読者上限。Shutdown 時は `DrainOnShutdown` で `--storage.remote.flush-deadline` (既定 1m) 内に送出。

### 3.8 CLI 構造 (浅く)
- `cmd/prometheus/main.go` (2271 行): kingpin (`a := kingpin.New(...)` main.go:414)。`serverOnlyFlag` (165) / `agentOnlyFlag` (175) ヘルパーがモード不一致フラグを PreAction で拒否。`--enable-feature` (652) が利用可能な実験機能一覧を持ち、`flagConfig.setFeatureListOptions` (232) が解決。`--write-documentation` (661) が CLI ドキュメント自動生成 (`docs/command-line/prometheus.md`)。
- 主なフラグ群: web.listen-address (繰返し可)・web.external-url・web.route-prefix・web.cors.origin (既定 `.*`)・web.user-assets・web.console.templates/libraries・web.page-title・web.enable-lifecycle・web.enable-admin-api・web.enable-remote-write-receiver・web.enable-otlp-receiver・web.remote-write-receiver.accepted-protobuf-messages・web.read-timeout・web.max-connections・web.max-notifications-subscribers・web.search.max-limit・storage.remote.*・storage.tsdb.* (隠しフラグ多数)・storage.agent.* (agent のみ)・scrape.adjust-timestamps・scrape.discovery-reload-interval・query.lookback-delta・query.timeout・query.max-samples・query.max-concurrency・rules.alert.for-outage-tolerance・rules.alert.resend-delay・rules.max-concurrent-evals・auto-gomaxprocs・auto-gomemlimit・agent。
- `cmd/promtool/main.go`: check (service-discovery/config/web-config/healthy/ready/rules/metrics)・query (instant/range/series/labels/analyze)・debug (pprof/metrics/all)・push metrics・test rules・tsdb (bench write / analyze / list / dump / dump-openmetrics / create-blocks-from openmetrics / …)。main.go:1098 の `boilerplateFlags` は隠しフラグの共通定義。

## 4. 依存関係とサプライチェーン
- **直接依存 109 / 全体 249** (go.mod)。主要:
  - 内部コア: `prometheus/client_golang v1.25.0`・`client_model`・`common v0.72.0`・`exporter-toolkit v0.20.0`・`sigv4 v0.5.0`・`alertmanager v0.34.1` (型のみ)・`otlptranslator` (OTel contrib)。
  - 構成管理/CLI: `alecthomas/kingpin/v2 v2.4.0`・`alecthomas/units`・`oklog/run v1.2.0`。
  - TSDB 系: `oklog/ulid/v2 v2.1.2`・`golang/snappy v1.0.0`・`klauspost/compress v1.20.1`・`edsrzf/mmap-go`・`dennwc/varint`・`gogo/protobuf v1.3.2`・`google.golang.org/protobuf v1.36.12`・`grafana/regexp` (drop-in for regexp、最適化)・`bboreham/go-loser`・`facette/natsort`。
  - ランタイム制御: `go.uber.org/automaxprocs`・`KimMachineGun/automemlimit v0.7.5`・`go.uber.org/atomic`。
  - クラウド SDK (SD 用): aws-sdk-go-v2 (多数サービス)・Azure SDK for Go (azcore/azidentity/armcompute/armnetwork)・google.golang.org/api・gophercloud/v2 (OpenStack)・hetznercloud/hcloud-go・linode/linodego・vultr/govultr・scaleway-sdk-go・ionos-cloud/sdk-go・ovh/go-ovh・digitalocean/godo・oracle/oci-go-sdk・kolo/xmlrpc (marathon)・go-zookeeper/zk。
  - Kubernetes: `k8s.io/api/apimachinery/client-go v0.37.1` + envoy xDS (`envoyproxy/go-control-plane`)。
  - OpenTelemetry: otel 1.46.0 系 (trace 配送・HTTP instrumentation)。
- **サプライチェーンの特徴**:
  - 上流 Go エコシステムの「一次依存」を直接引き、ベンダリングは行わない (`vendor/` なし、`go.sum` 780 行)。
  - ウェブ UI は別供給網: `web/ui/package.json` + pnpm (`web/ui/pnpm-lock.yaml`)・`web/ui/mantine-ui` (React 19・Mantine 9・Redux Toolkit・TanStack Query・CodeMirror・uPlot・lezer-promql/codemirror-promql を npm ワークスペース同梱)・旧 `react-app` (React 17 系、`--enable-feature=old-ui` で切替)。npm ライセンス一覧は `/assets/third-party-licenses.txt` として配布 (NOTICE 記載)。
  - renovate (`renovate.json`)・Dependabot (`.github/dependabot` ではなく SECURITY-INSIGHTS.yml に SCA 宣言) で更新。`automerge-dependabot.yml` と `approve-workflows.yml` が自動化。
  - protobuf 生成物 (`prompb/`・`prompb/io/prometheus/write/v2`) は buf (`buf.yml`・`buf-lint.yml`) で管理、生成器は `internal/tools` モジュールに pins 化。
- **セキュリティ上の含意**: クラウド SDK 数が多く TSDB/PromQL の中核 (`tsdb/`・`promql/`) は外部依存が `oklog/ulid`・`snappy`・`mmap-go`・`xxhash`・`grafana/regexp` 等に限定される (tsdb 配下の非 prometheus 依存を import 走査して確認: bboreham/go-loser, dennwc/varint, gogo/protobuf, golang/snappy, google/go-cmp, grafana/regexp, klauspost/compress, oklog/ulid, client_golang, common, go.uber.org/atomic 程度)。

## 5. ビルド・リレーズ構成
- **ビルドシステム**: `Makefile` → `Makefile.common` (include) + `.promu.yml`。promu (GitHub の Go リリースツール) が `build`/`crossbuild`/`tarball` を駆動。
  - バイナリ 2 本: `prometheus` (`./cmd/prometheus`)・`promtool` (`./cmd/promtool`)。
  - build tags: 全般 `netgo`, `builtinassets` (UI を埋め込み)、Windows は `builtinassets` のみ。
  - ldflags で `version.Version/Revision/Branch/BuildUser/BuildDate` を注入 (prometheus/common/version)。
  - Go バージョン: go.mod は `go 1.26.7`、`.promu.yml` は `1.27`、CI は `1.27.x` (.github/workflows/fuzzing.yml)。
  - parser は `go generate` + goyacc (`GOYACC_VERSION v0.6.0`) で `generated_parser.y` → `.y.go`。`make style` が gofmt/golangci-lint (`.golangci.yml`) を適用。
- **UI ビルド**: `make ui-install`/`ui-build` (web/ui/build_ui.sh、pnpm workspace)。`PREBUILT_ASSETS_STATIC_DIR` 指定でスキップ。`web/ui/assets_embed.go` が埋め込み。npm 依存更新は `scripts/npm-deps.sh`。
- **CI/CD** (.github/workflows): `ci.yml` (test/lint/build)・`fuzzing.yml` (FuzzParseMetricText / FuzzParseOpenMetric / FuzzParseMetricSelector / FuzzParseExpr / FuzzXORChunk / FuzzXOR2Chunk / FuzzParseProtobuf)・`codeql-analysis.yml`・`govulncheck.yml`・`scorecards.yml`・`buf.yml`/`buf-lint.yml` (protobuf)・`check_release_notes.yml`・`container_description.yml`・`prombench.yml` (性能ベンチ)・`repo_sync.yml`・`automerge-dependabot.yml`・`lock.yml`。
- **Docker / パッケージ**: `Dockerfile` (マルチステージ、distroless 相当の `Dockerfile.distroless` もある)。crossbuild 対象は aix/darwin/dragonfly/freebsd/illumos/linux/netbsd/windows (arm64 は公式ビルド対象)。tarball には `documentation/examples/prometheus.yml`・`LICENSE` を含む。
- **リリース**: `RELEASE.md` に手順、`CHANGELOG.md` は `## <semver> / <date>` 形式で maintainers が編集。`check_release_notes.yml` が PR のリリースノート記載を強制。
- **テスト基盤**: `promqltest` (PromQL のテストデータ駆動)・`web/api/testhelpers`・`util/teststorage`・`util/testwal`・`util/testrecord`。`compliance` モジュールは remote write プロトコル準拠テスト (独立 go.mod)。

## 6. 拡張点
上流が明示的に用意している差し替え/追加可能な接口 (静的解析で確認したもの):

| 区分 | インターフェース / 機序 | 場所 |
|---|---|---|
| ストレージ | `storage.Appender` / `AppenderV2` / `Queryable` / `ChunkQueryable` 実装 → `storage.NewFanout` に登録。remote adapter は `storage.remote.WriteClient` | storage/interface.go, storage/interface_append.go, storage/fanout.go, storage/remote/queue_manager.go:409 |
| リモート書込 | `WriteClient` 差し替え (リトライ・format 差異を吸収) | storage/remote/queue_manager.go:409, storage/remote/client.go |
| リモート読出 | `storage.SampleAndChunkQueryable` を `NewReadHandler` に渡す | storage/remote/read_handler.go:50 |
| Compactor | `tsdb.Compactor` インターフェース + `NewCompactorFunc`・`BlockPopulator`・`PostingsDecoderFactory`・`BlockExcludeFilterFunc` | tsdb/compact.go:54, tsdb/db.go:298,313, compact.go:873,193,195 |
| ブロック検証 | `BlocksToDeleteFunc` (retention 差し替え) | tsdb/db.go:300 |
| クエリアダプタ | `BlockQuerierFunc` / `BlockChunkQuerierFunc` | tsdb/db.go:302,304 |
| サービスディスカバリ | `discovery.Config` (Name/NewDiscoverer/NewDiscovererMetrics) + `RegisterConfig` | discovery/discovery.go:96, discovery/registry.go:50 |
| カスタム SD (外部プロセス) | HTTP SD (`http_sd`) + `documentation/examples/custom-sd/adapter` サンプル | discovery/http, documentation/examples/custom-sd/ |
| Config 型 | `UnmarshalYAMLWithInlineConfigs` による inline 構造の自動読み (新しい Config 型追加で YAML 対応) | discovery/registry.go:113 |
| ルール | `rules.GroupLoader`・`NotifyFunc`/`Sender`・`QueryFunc`・`RuleDependencyController`・`RuleConcurrencyController` | rules/manager.go:352,134,48,524,553 |
| PromQL parser | `promql.Parser` インターフェース (関数セットを Options で選択、実験関数のゲート) | promql/parser/parse.go:65, promql/engine.go (EngineOpts.Parser) |
| PromQL 解析プラグイン | `prettier.go`/`printer.go` の Pretty/印字規則、`Features` | promql/parser/prettier.go, features.go |
| クエリオプション | `QueryOpts` インターフェース (HTTP ヘッダから per-step stats・ST を選択) | promql/engine.go:196, web/api/v1/api.go:657 |
| Web ルーティング | `web.Options`・`apiV1.Register`・`api.InstallCodec` (protobuf/json/snappy 等のレスポンス符号) | web/web.go:474 以降, web/api/v1/api.go:397 |
| ストレージ連携 | `storage.Secondary` (B的工作原理: fanout 経由で page) | storage/secondary.go |
| テンプレート | Go text/template + `template.RegisterFeatures` | template/template.go, cmd/prometheus/main.go:945 |
| トレース | `tracing.Manager` (OTLP) | tracing/ |
| クラウド SD 除去 | build tag `remove_all_sd`・`enable_<name>_sd` (`plugins/plugin_*.go`) | plugins/plugin_aws.go 等 27 ファイル |
| スキーマ拡張 | `schema/labels.go` (UTF8 メトリック名バリデーション) | schema/labels.go |

**拡張の実態**: 隷属プラグイン機構 (動的ロード) はなく、拡張は「同一パッケージを import して interface を満たす実装を注入」「プロセス外で http_sd / remote write と話す」の 2 択。カスタム SD は Go で書くプロキシアダプタ (documentation/examples/custom-sd) が公式ガイド。

## 7. セキュリティ姿勢 (上流が文書化した内容のみ)
上流のドキュメント・リポジトリメタデータに基づく記載 (本解析での独自評価は §8)。

- `SECURITY.md`: 脆弱性報告は https://prometheus.io/docs/operating/security/ を参照。連絡先は prometheus-team@googlegroups.com (SECURITY-INSIGHTS.yml の security-contacts)。
- `SECURITY-INSIGHTS.yml`: ライフサイクル active (bug-fixes-only: false)、PR 受入可、SCA=Dependabot (latest・CI 統合・リリース前実行)、SAST=CodeQL (同)。distribution-points は GitHub releases。
- CI のセキュリティ関連: `codeql-analysis.yml`・`govulncheck.yml` (依存脆弱性スキャン)・`scorecards.yml` (OSSF Scorecard)・`fuzzing.yml` (上記 7 ファザー)。`automerge-dependabot.yml`。
- 上流ドキュメント (`docs/configuration/https.md`): 基本認証と TLS は **experimental** であり、`--web.config.file` で bcrypt ハッシュの basic_auth_users と TLS 証明書を指定。デフォルトでは認証なし (0.0.0.0:9090)。
- 既定で保護される境界: 管理 API は `--web.enable-admin-api` が無いと 403 (api.go:486-499, web.go:595)・lifecycle (`/-/reload`, `/-/quit`) は `--web.enable-lifecycle` 必須・remote write 受信と OTLP 受信は既定無効 (main.go:475-482)・CORS は `--web.cors.origin` の完全アンカー正規表現 (既定 `.*` なので注意)・接続数制限 `--web.max-connections`・クエリ制限 (`--query.timeout`・`--query.max-samples`・`--query.max-concurrency`)・remote read のサンプル/同時実行/フレームバイト上限 (main.go:597-604)。
- データ保護: ローカル WAL/ブロックは平文 (保存時暗号化なし)。削除は tombstones + 保持期間ベース (`RetentionDuration`, `BeyondTimeRetention`, `BeyondSizeRetention`)。
- Secret の扱い: `docs/configuration/https.md` はパスワードをファイルに書く形式を採る。remote write の認証情報は config ファイル経由 (`authorization`/`basic_auth`/`sigv4`/`oauth2`/`azuread`/`googleiam`)。`validateAuthConfigs` (config.go:1579) が整合性を検証。

## 8. LunaLabs での評価 (採否・方式・リスク)
### 方式判定: **方式 B (コンポーネント流用 + 要所のみ独自実装) を推奨**。全面リライト (方式 D) は不採択。
Prometheus は「単体の完成品」であり、LunaLabs のニーズ (大量並列エージェントの実行メトリクス収集・保持・照会) に対する最も早い解。TSDB・PromQL・SD は単体で完成度が高く、独自実装する学習/保守コストが見合わない。ただし全バイナリを交付するのではなく、**Go ライブラリとして必要な部分だけを組み込む**か、**別プロセスの Prometheus を立てて HTTP API/remote write で接続する**かの二択。

### 推奨する使い分け
| ニーズ | 方式 | 根拠 |
|---|---|---|
| エージェント実行状況の集約監視・アラート | **A (公式バイナリ/イメージをそのまま運用)** | single binary・`--agent` モードで remote write のみにもでき、Rust/C++/Node 実装から client_golang で /metrics 露出するだけで済む |
| 収集した系列の保存・クエリ | **B (`tsdb` パッケージを Go から直接利用)** | `tsdb.DB` は独立して開ける (`tsdb.Open` + `Options`)。`go.mod` の外部依存は少なく (ulid・snappy・mmap-go・xxhash 等)、vendor 化しても負荷は小さい |
| カスタムクエリ言語の評価器が必要 | **B (`promql` パッケージ流用)** | `promql.NewEngine` + `parser.NewParser` で式の評価が完結。評価器は 4500 行だが pure Go で stdlib + otel のみ |
| PromQL 言語そのものの再実装 | **C (クリーンルーム)** | 独自 DSL が別途必要になった時のみ。§9 参照 |
| 独自 SD (内部エージェント名簿など) | **A/B 混在** | `http_sd` で外部から供給するか、Go 側に `discovery.Config` を実装 |

### リスク
1. **TSDB の実装密度が極めて高い**: head の stripe series 設計 (16384 ストライプ)、mmap chunk 管理 (`chunks_head` + `ChunkDiskMapper`) と write queue、isolation (append-ID watermark) と truncation の相互作用は、修正・拡張時の理解コストが大きい。`tsdb/head.go` + `head_append.go` + `head_append_v2.go` + `head_read.go` だけで 1 万行超。
2. **実験的な機能群の扱い**: 3.14.0-dev には `openmetrics2`・`otlp-deltatocumulative`・`st-storage`・`st-synthesis`・`xor2-encoding`・`search-api`・`concurrent-rule-eval`・`delayed-compaction`・`created-timestamp-zero-ingestion`・`memory-snapshot-on-shutdown`・`use-uncached-io`・`zstd-scrape`・`type-and-unit-labels`・`promql-*` など多数の `--enable-feature` があり、既定無効・破壊的変更あり得る。本番組込時は有効機能を固定する必要がある。
3. **デフォルトのセキュリティ境界**: 認証なし・CORS 既定 `.*`。LunaLabs 内部 NW では `--web.config.file` (TLS+basic auth) か上流リバースプロキシを必ず前置させる。
4. **依存の広さ**: direct 109 モジュール。特にクラウド SD 用 SDK (aws/azure/gcp/oci/oracle 等) は使わなければ build tag (`remove_all_sd`) で除去可能だが、既定バイナリには含まれる。サプライチェーン面積の削減なら `remove_all_sd` + 使用 SD のみ `enable_*_sd` の再ビルドを検討。
5. **保持と性能**: retention 既定 15d・WAL 128MB セグメント・compaction は CPU/IO を消費。RPi4 4GB クラスでの常用はメモリ制約 (`--auto-gomemlimit`) の設定が必要。
6. **ライセンス**: Apache-2.0。NOTICE の同梱 JS ライブラリ (MIT) を含めた再配布時の attribution 対応が必要。派生物のライセンス変更は自由。

## 9. クリーンルームリライト候補コンポーネント (Wave 2 への提案・具体名)
「上流の設計を参考に、LunaLabs が独自実装しても価値がある」ものを優先度順に挙げる。**推測で埋めず、静的解析で確認できた範囲のみ記載。**

### 9.1 優先度 high: **ラベル集合と hash ベースの系列索引 (`model/labels` + `tsdb/head.go` の stripeSeries)**
- 対象: `model/labels` (型・ScratchBuilder・hash)・`tsdb/head.go:2385` の `seriesHashmap`/`stripeSeries` と `setUnlessAlreadySet`。
- 理由: 大量並列エージェントが吐く系列の「同一性判定」と「ロック競合の回避」は他システム (メトリクス・ジョブ・ファイル索引) でも必要。ストライプ分割 + hash 衝突時再ハッシュは小さく独立した設計判断。
- 境界: labels の並び順規約・ScratchBuilder によるゼロアロケーション合成が核。

### 9.2 優先度 high: **WAL のページング + CRC + セグメント切替 (`tsdb/wlog/wlog.go`)**
- 対象: `wlog.WL` の `log`/`flushPage`/`nextSegment`/`Repair`、record header (7 バイト) + Castagnoli CRC32、圧縮 (snappy/zstd) の切替、`SegmentName` の命名規則。
- 理由: クラッシュ回復はどのストレージでも必要。上記の「ページバッファ → 部分 flush → 壊れた末尾の切捨て」という構造は小さく、検証も Redis の AOF 相当で理解しやすい。
- 注意: record 型は TSDB 固有 (`Series=1`/`Samples=2`/`Tombstones=3`/…) なので、LunaLabs 用には別の型定義に差し替える。

### 9.3 優先度 high: **Gorilla 系 float チャンク符号 (`tsdb/chunkenc/xor.go` と `xor2.go`)**
- 対象: XOR 圧縮のビットストリーム (`bstream.go`・`varbit.go`)、`chunkenc.Chunk` interface (Append/Iterator/NumSamples/Encoding)、`xor2.go` の開始タイムスタンプ (ST) 対応。
- 理由: 時系列の step 非依存・値差分の符号化は圧縮率と引き換えに学習効果が高い題材。上流の実装は 15k/26k 行と読みやすく、テスト (`xor_test.go`・`xor2_test.go`) も整備されている。

### 9.4 優先度 medium: **relabel パイプライン (`model/relabel`)**
- 対象: `relabel.Process` (keep/drop/labelmap/labeldrop/replace/hashmod など)・`scrape.go:650` の `mutateSampleLabels`・`resolveConflictingExposedLabels`。
- 理由: 純粋な「ラベル集合の変換関数」であり、外来 I/O を持たない。LunaLabs のエージェント属性フィルタ・正規化にそのまま転用できる。

### 9.5 優先度 medium: **PromQL の字句・構文・評価の中核 (`promql/parser` + `promql/engine.go` の `evaluator`)**
- 対象: `lex.go` のトークン化・`generated_parser.y` の文法 (式の優先順位・`@` modifier・subquery の入れ子)・`engine.go` の `rangeEval` (ステップ反復)・`matrixIterSlice` (range selector のストリーム評価)・`VectorBinop` (on/ignoring/group_left/right のマッチング)・`aggregation`/`aggregationK`。
- 理由: 「クエリ言語のフロントエンドと評価ループ」は LunaLabs が将来的に独自 DSL を作る際の直接の参照実装。ただし 4500 行の評価器全体は大きいので、**parser + AST + rangeEval の骨格のみ**を対象範囲にするのが現実的。

### 9.6 優先度 medium: **inverted index (postings) の読み書き (`tsdb/index/index.go`)**
- 対象: `index.go` の Writer/Reader、symbol table・series entries・label index・postings・offset table、`index.Serialize`、`labelValuesWithMatchers` 相当の postings 交差。
- 理由: 「属性 → ID 集合」の索引は Terraform の state・ファイル検索・依存グラフでも使える。上流フォーマット (magic + TOC) は単純で、LunaLabs 用フォーマットの設計見本になる。

### 9.7 優先度 low: **remote write のキューイング (`storage/remote/queue_manager.go`)**
- 対象: shard 並列・`calculateDesiredShards`・指数バックオフ・`pendingData` と `populateTimeSeries`、メタデータ送信。
- 理由: 送信先 (local TSDB・外部ストア) への defensible な配送は他用途でも使えるが、Prometheus 固有の形式 (prompb) 依存が強い。

### 9.8 採択しない / 対象外
- **TSDB 全体 (head+block+compaction+query の完全再実装)**: 4 万行規模。ライブラリとして `tsdb.Open` を使う方が遥かに安い。
- **PromQL エンジン全体**: 同上 (`promql.NewEngine`)。
- **SD 28 機構の再実装**: クラウド API の追従コストに対し LunaLabs の得益が小さい。`file_sd`・`http_sd`・`static_configs` の 3 つだけを使う。
- **Web UI (React/mantine)**: 別カテゴリで評価済み (Grafana 等と比較)。ここでは対象外。

## 出典 (URL・commit・ファイルパス)
- URL: https://github.com/prometheus/prometheus
- commit: `2213c3c192574b8a339acd336ea6385974a7567b` (origin/main、shallow、2026-10-09T09:36:32Z)。ローカル: `C:\Users\neko-\AppData\Local\Temp\opencode\oss5-prometheus` (`git clone --depth 1`)
- clone 日時: 2026/10/10 09:12 (JST)。commit 時刻は `git log` を使わず pack file の commit オブジェクトを直接読んで取得 (本タスクの制約に従い git コマンドは clone のみ使用)。
- 主要ファイル (抜粋):
  - `LICENSE`・`NOTICE`・`SECURITY.md`・`SECURITY-INSIGHTS.yml`
  - `go.mod`・`go.work`・`go.sum`・`.promu.yml`・`Makefile`・`Makefile.common`・`Dockerfile`・`renovate.json`
  - `cmd/prometheus/main.go`・`cmd/promtool/main.go`
  - `scrape/manager.go`・`scrape/scrape.go`・`scrape/target.go`
  - `discovery/manager.go`・`discovery/registry.go`・`discovery/install/install.go`・`discovery/refresh/refresh.go`・`discovery/targetgroup/targetgroup.go`
  - `tsdb/db.go`・`tsdb/head.go`・`tsdb/head_append.go`・`tsdb/head_append_v2.go`・`tsdb/head_read.go`・`tsdb/head_wal.go`・`tsdb/block.go`・`tsdb/compact.go`・`tsdb/querier.go`・`tsdb/exemplar.go`・`tsdb/isolation.go`・`tsdb/ooo_head.go`・`tsdb/goversion/` (binfmt 互換)
  - `tsdb/wlog/wlog.go`・`tsdb/wlog/checkpoint.go`・`tsdb/wlog/watcher.go`
  - `tsdb/chunkenc/{chunk,xor,xor2,histogram,float_histogram,varbit,bstream}.go`
  - `tsdb/chunks/{chunks,head_chunks,queue}.go`・`tsdb/index/index.go`・`tsdb/record/record.go`・`tsdb/encoding/encoding.go`・`tsdb/docs/format/{README,index,chunks,head_chunks}.md`
  - `promql/engine.go`・`promql/functions.go`・`promql/quantile.go`・`promql/value.go`・`promql/parser/{lex,parse,ast,functions,prettier,printer}.go`・`promql/parser/generated_parser.y`
  - `web/web.go`・`web/api/v1/api.go`・`web/api/v1/openapi*.go`・`docs/querying/api.md`・`docs/management_api.md`
  - `config/config.go`・`docs/configuration/{configuration,https}.md`
  - `rules/manager.go`・`rules/group.go`・`rules/alerting.go`・`notifier/{manager,sendloop,alertmanager}.go`
  - `storage/{fanout,remote}.go` 系・`model/{labels,relabel,histogram}/`

## 確信度 (high/medium/low) と未検証事項
### high (コード実読で確認)
- ライセンス (Apache-2.0)・SPDX・NOTICE 構成。
- モジュール構成・Go ファイル数/行数・直接依存数。
- scrape ループの呼び出し順と主要関数の責務 (main.go 配線 → scrape.Manager → scrapePool → scrapeLoop → appender)。
- TSDB のディスク構成・WAL record 型・compaction range class の算出式・index フォーマットの節構成。
- PromQL の parser/AST/evaluator の分離構造と存在しない planner。
- HTTP API v1 のルート一覧とゲート機構。
- SD の Config/Discoverer インターフェースと 28 機構の一覧。
- Alertmanager が別プロダクトである点・notifier の通知経路・`/api/v2/alerts`。
- ビルド (`promu`・2 バイナリ・build tags) と CI ワークフロー一覧。
- 拡張点インターフェースの一覧 (本文表の全項目)。

### medium
- 各関数の内部挙動の正確な意味 (関数名・責務は確認したが、分岐網羅までは未実施)。特に `head_append_v2.go`・`compact.go`・`querier.go` の postings 交差最適化。
- セキュリティ追加措置の実効性 (認証・CORS の既定値は確認したが、攻撃面評価は実施していない。上流文書の範囲のみ)。
- 並列度・性能特性 (ベンチマーク未実施・静的解析のみ)。

### low / 未カバー (推測で埋めていない)
- **実ビルド・実テストは未実施** (静的解析のみ)。`go build`・`go test ./tsdb/...` 等は実行していない。
- `promqltest` の具体的内容・`documentation/examples/remote_storage` の動作は未検証。
- `compliance` モジュールのテスト内容は未確認。
- `web/ui/mantine-ui` のコード (React) は構成のみ確認。UI の具体的な機能網羅は未実施。
- Web API v1 の全エンドポイントのパラメータ詳細 (`openapi.yaml` は未生成のため `openapi_*.go` の宣言のみ)。
- `rules/` の並行評価 (`concurrent-rule-eval`) の詳細挙動。
- OOM/GC チューニング (`updateGoGC` main.go:1765) や `--auto-gomemlimit` の効果定量は未検証。
- `prompb/io/prometheus/write/v2` (RW2 プロトコル) の詳細は未検証。
- `discovery/xds` (envoy/istio/kuma) の内部実装は未確認。
- `internal/`・`util/` の小パッケージ群は個別未確認。

## 次アクション
1. 本レポートを Supervisor [asagiri](agents/list/asagiri.md) が `projects/software/oss5/OSS-REGISTER.md` に採否登録 (license=Apache-2.0, 版=3.14.0-dev) し、PRO-B1 (clean-room) の起動判断へ。
2. **PRO-B1 (prometheus-clean) への入力**: §9.1〜9.4 (labels/stripe hash・WAL ページング・XOR chunk・relabel) を第一スコープ候補として提案。開始前にユーザーへ「法律回避のための clean-room 条件 (上流コードを読まず仕様書のみ参照)」の確認を取る。
3. **実測フェーズ (別タスク推奨)**: Windows 上で `go build ./cmd/prometheus` は Go ツールチェーンが必要 (本環境に Go が未確認のため未実施)。`tsdb` 単体の `go test` が動く環境を整備できれば、Wave 3 の性能比較 (RPi4 実機への組込) の前提になる。
4. **セキュリティ観点**: 既定 CORS `.*` と認証なしは LunaLabs への導入時に必ず `--web.config.file` またはリバースプロキシで塞ぐ。`remove_all_sd` build tag で攻撃面・バイナリサイズを削減するかを PRO-B1 で検討。
5. **依存削減検討**: 使わないクラウド SD を build tag で落とした `prometheus-slim` 相当の構成を `projects/software/oss5/projects/prometheus-slim` として切り出す価値 (TSDB 配下の外部依存は小さいことを確認済み)。
