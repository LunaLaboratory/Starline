# 014-duckdb-eval

- カテゴリ: C
- 対象: DuckDB@v2.0.0-dev (branch v2.0-cyanoptera, commit 6b6099a3e9787f1b32c59fab61fcdd1d3bc835cd) / https://github.com/duckdb/duckdb
- 実施日: 2026/10/10
- 実行者: subagent-oss3-duckdb (派遣元: shinonome v1)

## 要約 (3行以内)

DuckDB は MIT ライセンスのプロセス内 (組み込み) 分析型 SQL エンジンで、LunaLabs の「ベンチマーク結果やログの分析」(catalog §3) に最小の統合工数で適合する。
ライセンス互換 (MIT + 依存もすべて permissive)・保守は極めて活発 (1〜2 か月に bugfix、3〜6 か月に minor) で、フォークやクリーンルーム再実装は不要。
推奨は「公式バイナリ/ライブラリの**採用 (ラッパー利用)**」。ただし単一ファイル DB の単一ライタ制約・untrusted SQL のサンドボックス要件・2.0 dev ブランチの仕様変動リスクを運用で担保する。

## 詳細

以下、依頼された 9 項目 (ライセンス・保守状況・機能マトリクス・同時実行/並列/復旧・運用負荷・LunaLabs 適合性・形態・結論・住み分け) の順に、一次資料に基づく事実と推測を分けて記述する。

### 1. 結論 (先に述べる)

**推奨: 採用 (adopt) — ただし「そのまま利用する」形で、fork も clean-room 再実装も行わない。**

| 判定軸 | 結論 | 根拠 (一次資料) |
|---|---|---|
| ライセンス | MIT。派生物・商用・組み込みすべてに追加条件なし | `LICENSE` (repo root), GitHub API `license.spdx_id = "MIT"` |
| 法務リスク | 依存に copyleft (GPL/AGPL/LGPL) がない | `third_party/*/LICENSE` 全33ディレクトリを走査 (詳細 §3) |
| 保守 | 2026-10-10 時点で push 継続中、1〜2 か月に bugfix | GitHub API `pushed_at`, `releases` 30件 |
| 機能 | Parquet/CSV/JSON/Arrow・ウィンドウ関数・ICU・TPCH | `extension/`, `src/function/table/` |
| 統合工数 | libduckdb 埋め込み or CLI ラップで数日 | `scripts/amalgamation.py`, `src/main/capi/` |
| 主リスク | 単一ファイル DB の単一ライタ・組み込みの権限境界なし・2.0 dev の変動 | `src/common/local_file_system.cpp`, `SECURITY.md` |

**副次提案**: LunaLabs の「AI エージェントが upstream に PR を送る」運用は DuckDB の `AI_POLICY.md` が明示的に禁じているため、PR 送出は人間が行う方針にする (§4.5)。

### 2. 評価対象とバージョン特定

[事実] ローカル clone (読み取り専用) は `C:\Users\neko-\AppData\Local\Temp\opencode\oss-duckdb`。reflog は 1 行のみで
`clone: from https://github.com/duckdb/duckdb` (2026-10-09T21:41:14Z)。`shallow` マークあり (浅い clone)。

[事実] ブランチは `refs/heads/v2.0-cyanoptera`、HEAD は `6b6099a3e9787f1b32c59fab61fcdd1d3bc835cd`。
`packed-refs` にも同一ハッシュが `refs/remotes/origin/v2.0-cyanoptera` として存在。

[事実] `scripts/ci/release_version.txt` の内容は `2.0`。`CMakeLists.txt` (L547-572) はこのファイルを読み、
`DUCKDB_VERSION` を `v2.0.0-dev<dev_iteration>` として組み立てる。dev_iteration は `git rev-list --count HEAD` だが、
clone が shallow のため本レポートでは確定できない。よって本レポートのバージョン表記は
**v2.0.0-dev (branch v2.0-cyanoptera, commit 6b6099a3)** とする。

[事実] HEAD commit は packfile から直接読み出した (git コマンド不使用)。結果:

- tree `473f9deb1d070d4c7bfa31dc7da0b1924a4d64fa`
- parent x2 (merge commit): `3350530b4b15b66ae2ba5bf78232b318cbc605eb`, `3d23ddcbdae4bd265ca30c61cba1dc1edcae1339`
- author `Max Gabrielsson <max@gabrielsson.com> 1791575072 +0000` (= 2026-10-09T19:31:12Z)
- committer `GitHub <noreply@github.com>`、GPG 署名あり (`gpgsig` ブロックを確認)
- コミットメッセージ: "Allow windows_amd64 extension build failures on pull requests (#26822)"

[事実] 参考までに、GitHub API 上の最新の安定リリースは `v1.5.6` (2026-09-27、"DuckDB v1.5.6 Bugfix Release")。
つまり clone は 1.5.x 系の**次期メジャー (2.0) の開発ブランチ**であり、1.5.6 の約 2 週間後以降の trunk 相当である。

[推測] 2.0 の開発ブランチを採用評価の一次資料にしているため、細部 (設定名・ファイルレイアウト) は
1.5.x と一部差異する可能性がある。LunaLabs が実際に導入するなら **1.5.x (LTS 的運用) または 2.0 正式版** を選ぶこと。

### 3. ライセンス評価

ライセンスは LunaLabs の採用判断で最も強い制約になりうるため、repo root の `LICENSE` 実物と `third_party/` 配下の全 33 ディレクトリを走査して確認した。

#### 3.1 本体

[事実] `LICENSE` (repo root) は MIT License。1 行目は `Copyright 2018-2026 Stichting DuckDB Foundation`。
条文は "Permission is hereby granted, free of charge, to any person obtaining a copy ... to deal in the
Software without restriction" で、無保証・著作権表示の保持が唯一の条件。SPDX 識別子は `MIT`。

[事実] GitHub API `/repos/duckdb/duckdb` の `license` は `{"key":"mit","name":"MIT License","spdx_id":"MIT"}` で
ローカル `LICENSE` と一致。著作権表記先は DuckDB Foundation (Stichting) であり、Hannes Mühleisen 個人ではない。

[解釈] MIT は LunaLabs にとって最軽量。組み込み・改変・再配布・有料製品への同梱すべてに追加許諾が不要。
notice の保持だけを LUNA 側の NOTICE/Third-party 一覧に転記すればよい。

#### 3.2 依存 (third_party) — 全33ディレクトリを走査

[事実] `third_party/` 配下の LICENSE 相当ファイルを各ディレクトリで先頭 4000 文字読みして分類した結果:

| ディレクトリ | 判定 | 備考 |
|---|---|---|
| brotli | MIT-like | Brotli Authors |
| concurrentqueue | MIT-like | "applies to everything in this repository" |
| fast_float | MIT-like | |
| fastpforlib | Apache-2.0 | 整数圧縮ライブラリ |
| fmt | MIT-like | Victor Zverovich |
| fsst | MIT | |
| httplib | MIT | yhirose/cpp-httplib |
| hyperloglog | MIT-like | Art.sy |
| jaro_winkler | MIT-like | |
| jemalloc | BSD-2-Clause 系 | `ENABLE_JEMALLOC` 既定 TRUE |
| lz4 | BSD-2-Clause 系 | |
| mbedtls | Apache-2.0 | |
| miniz | MIT-like | |
| parquet | Apache-2.0 | |
| pcg | MIT-like | |
| pdqsort | zlib 系 (permissive) | "provided 'as-is'" + origin 表示 |
| re2 | BSD-3-Clause | 正規表現 |
| ska_sort | BSL-1.0 | |
| skiplist | MIT | |
| snappy | BSD-3-Clause | |
| tdigest | Apache-2.0 | |
| thrift/thrift | Apache-2.0 | パスは `third_party/thrift/thrift/LICENSE` |
| utf8proc | MIT-like | Unicode 処理 |
| vergesort | MIT | |
| yyjson | MIT | |
| zstd | BSD-3-Clause (もとは BSD/GPL  dual) | |

[事実] `catch` と `imdb` は LICENSE ファイルを持たない (catch はヘッダーオンリーのテストフレームワーク、imdb は同梱の小規模ツール)。

[事実] 走査結果に GPL / LGPL / AGPL / SSPL / BUSL / Elastic / Commons Clause といった strong copyleft あるいは
source-available 系ライセンスは **1 件も検出されなかった**。属人性のある "unknown" も 0 件。

[解釈] DuckDB の**バイナリ配布物**は MIT + (MIT-like / Apache-2.0 / BSD / BSL-1.0) の集合になり、
LunaLabs のクローズド製品へバンドルしても派生物全体のライセンス化は発生しない。
§3.1・§3.2 の一次資料はすべて本 clone 内のファイルパスとして §出典 に列挙済み。

#### 3.3 拡張 (extension) のライセンス上の扱い

[事実] in-tree extension は `extension/extension_config.cmake` (L11-17) に `duckdb_extension_load` として
列挙された `core_functions` / `parquet` / `json` / `icu` の 4 つ。他に `tpch` / `tpcds` / `autocomplete` /
`delta` / `demo_capi` / `loader` がツリー内にある。これらも同じ repo の LICENSE (MIT) に従う。

[事実] 外部ツリー拡張 (OOTE) は `.github/config/scanner.cmake`・`cloud.cmake`・`search.cmake` が
`include()` する形で列挙される: `sqlite_scanner`, `postgres_scanner`, `mysql_scanner`, `odbc_scanner`,
`aws`, `azure`, `glue`, `httpfs`, `iceberg`, `ducklake`, `encodings`, `fts`, `spatial`, `vss`。

[推測] OOTE は**別リポジトリ**なので個別にライセンス確認が必要。LunaLabs が実際に読み込む extension
(特に `httpfs`・`aws`・`sqlite_scanner`) は採用判断時にそれぞれ LICENSE を確認すること (§次アクション)。

#### 3.4 ライセンス結論

[事実] LICENSE 一次資料: `LICENSE` (repo root) = MIT (Copyright 2018-2026 Stichting DuckDB Foundation)。
SPDX: `MIT`。依存 33 ディレクトリはすべて permissive (MIT / MIT-like / Apache-2.0 / BSD-2 / BSD-3 / BSL-1.0 / zlib 系) で copyleft 0 件。

[解釈] 結論として、DuckDB の採用は**ライセンス上の障壁ゼロ**。LunaLabs のプロプライエタリ製品に静的/動的リンクしても
ソース公開義務は発生しない。ただし OOTE 16 種は別 repo のため対象外 (§3.3)。

### 4. 保守状況 (clone から読み取れる範囲 + GitHub API)

clone は shallow のため `git log` ベースの解析は使えない。clone 内の CI 定義・テスト資産と、GitHub API の releases / contributors / repo メトリクスから保守状況を推定する。

#### 4.1 リリース頻度

[事実] GitHub API `/releases?per_page=30` を取得し、直近 30 件を日付順に確認:

| バージョン | 種別 | リリース日 |
|---|---|---|
| v1.5.6 | bugfix | 2026-09-27 |
| v1.5.5 | bugfix | 2026-07-21 |
| v1.5.4 | bugfix | 2026-06-16 |
| v1.4.5 | bugfix (並行保守) | 2026-06-14 |
| v1.5.3 | bugfix | 2026-05-19 |
| v1.5.2 | bugfix | 2026-04-10 |
| v1.5.1 | bugfix | 2026-03-19 |
| v1.5.0 | minor ("Variegata") | 2026-03-06 |
| v1.4.4 | bugfix | 2026-01-22 |
| v1.4.3 | bugfix | 2025-12-08 |
| v1.4.2 | bugfix | 2025-11-11 |
| v1.4.1 | bugfix | 2025-10-03 |
| v1.4.0 | minor ("Andium") | 2025-09-15 |
| v1.3.2 | bugfix | 2025-07-07 |
| v1.3.1 | bugfix | 2025-06-16 |
| v1.3.0 | minor ("Ossivalis") | 2025-05-21 |
| v1.2.2 | bugfix | 2025-04-07 |
| v1.2.1 | bugfix | 2025-03-05 |
| v1.2.0 | minor ("Histrionicus") | 2025-02-05 |
| v1.1.3 | bugfix | 2024-11-02 |
| v1.1.2 | bugfix | 2024-10-14 |
| v1.1.1 | bugfix | 2024-09-23 |
| v1.1.0 | minor ("Eatoni") | 2024-09-08 |
| v1.0.0 | minor ("Nivis") | 2024-05-29 |
| v0.10.3 | bugfix | 2024-05-22 |
| v0.10.2 | bugfix | 2024-04-17 |
| v0.10.1 | bugfix | 2024-03-18 |
| v0.10.0 | minor ("Fusca") | 2024-02-13 |
| v0.9.2 | bugfix | 2023-11-13 |
| v0.9.1 | bugfix | 2023-10-11 |

[事実] minor の間隔は 2025-02-05 → 2025-05-21 (3.5 か月) → 2025-09-15 (3.8 か月) → 2026-03-06 (5.7 か月)。
bugfix の間隔はおおむね 1〜2 か月。`SECURITY.md` L61 にも "We generally publish a new DuckDB release every few weeks" とある。

[事実] 2026-06 には 1.4.5 と 1.5.4 が**併売**されている (1.4.5 = 2026-06-14, 1.5.4 = 2026-06-16)。
これは旧 minor 系列にもバックポートしていることを示す。

[解釈] リリース頻度は LunaLabs の期待を十分に満たす。ただし minor が 3〜6 か月で、セマンティックに
「破壊的変更なし」を標榜しているため、LunaLabs は **bugfix 系列に追従し、minor は計画的に上げる** 運用が適切。

#### 4.2 活発度 (GitHub API、2026-10-11 取得)

[事実] `/repos/duckdb/duckdb` の主要メトリクス:

- `created_at`: 2018-06-26 (約 8 年前から継続)
- `pushed_at`: 2026-10-10T10:48:02Z (調査時点の前日)
- `stargazers_count`: 42,095 / `forks_count`: 3,903 / `subscribers_count`: 278
- `open_issues_count`: 1,071
- `size`: 534,465 KB (約 522 MB、git 内部表現)
- `language`: C++、`topics`: analytics / database / embedded-database / olap / sql
- `default_branch`: **v2.0-cyanoptera** (2.0 が trunk)
- `license.spdx_id`: MIT

[事実] コントリビュータ: `/contributors?per_page=100` の 1 ページ目だけで **100 名**、
コミット数合計 74,363。上位は Mytherin (26,790) / Tishj (7,426) / pdet (5,425) / hannes (3,623)。

[事実] `/contributors&per_page=100&page=8` は空配列。したがって総コントリビュータ数は **701〜800 名**の範囲。

[解釈] 42k star・総コミット上位 100 名だけで 7.4 万・コントリビュータ 700+ は、
「個人プロジェクト」ではなく組織的に維持されている証拠。単独メンテナの bus factor リスクは低い。

#### 4.3 clone から読み取れる開発プロセス

[事実] `.github/workflows/` に 33 のワークフロー (Main.yml / OSX.yml / Windows.yml / Android.yml /
NightlyTests.yml / ExtendedTests.yml / cifuzz.yml / coverity.yml / Regression.yml 等)。

[事実] `Main.yml` は runner として `linux_arm64`・`macos_arm64`・`macos_14_arm64`・`linux_musl` を参照し、
`extra_exclude_archs=windows_amd64` 等のarch フィルタを持つ。CI に **aarch64 / musl / wasm** が明示されている。

[事実] HEAD commit のメッセージ (§2) は CI 上の allow-failure 制御の変更で、PR 起点 (#26822) の merge。
つまり近年の開発は「PR → GitHub Actions → squash/merge」フロー。

[解釈] arm64 / musl / Windows / macOS / Android を CI 対象に含むため、Raspberry Pi 4 (aarch64) への
移植性は一次資料で担保されている (§7.3 で運用負荷の側面から再評価)。

#### 4.4 テスト資産の規模 (clone から実測)

[事実] 拡張子別のファイル数・行数を clone 全体でカウントした (git コマンド不使用):

| 領域 | ファイル数 | 行数 |
|---|---|---|
| `src/**.cpp` | 1,632 | 472,402 |
| `src/**.hpp` | 1,633 | 183,364 |
| `src/**.h` | 8 | 32,334 |
| `src/**.gram` | 42 | 3,498 |
| `extension/**.cpp` | 298 | 120,226 |
| `extension/**.hpp` | 155 | 73,107 |
| `test/**.test` | 5,319 | 466,510 |
| `test/**.test_slow` | 810 | 222,311 |
| `test/**.cpp` | 288 | 103,255 |
| `benchmark/**.benchmark` | 1,178 | 19,939 |
| `third_party/**.{c,cc,cpp,h,hpp}` | 565 | 372,203 |

[解釈] C++ 実装 (src の cpp+hpp) は約 655,766 行。依頼説明の「約 60 万行」と一致。
SQL テストだけで **6,129 ファイル / 688,821 行**。これは「テストが仕様書」として機能している規模であり、
LunaLabs が遭遇した挙動の多くは upstream test に既存ケースとして存在する可能性が高い (調査コストの削減)。

#### 4.5 開発ガバナンス (AI を使う LunaLabs にとって重要)

[事実] `AI_POLICY.md` が repo root に存在し、L26 に "**Autonomous agents are not allowed to be used for
contributing to this project**"、L27 に "Pull requests that appear in violation of this will be closed,
perhaps without notice." と明記。L13-15 は AI 生成コメントの禁止も述べる。

[事実] `AGENTS.md`・`CLAUDE.md` も同梱 (エージェント向けの案内)。ただし上記禁止は upstream contribution に対するもの。

[解釈] LunaLabs の作業エージェントが「偶然見つけた bug を upstream PR で貢献」する運用は禁止されている。
修正は LunaLabs 側のフォーク/ローカルパッチで保持するか、**人間が内容を理解した上で PR を書く**こと。
issue 報告 (L17-18: "describe the problem in your own words") も同様。

### 5. 機能マトリクス

[事実] 以下はすべて clone 内のファイル/ディレクトリ構造と設定ファイルから確認した。

#### 5.1 SQL 機能 (一般的)

| 機能 | 有無 | 根拠 (clone 内パス) |
|---|---|---|
| ウィンドウ関数 | あり | `src/function/window/` (ranking, rows, value の 3 ディレクトリ + `window_executor.cpp` 等 19 ファイル) |
| 相関サブクエリ / 任意のネスト | あり (README 主張) | `README.md` L18 "arbitrary and nested correlated subqueries" |
| CTE (WITH)・再帰 CTE | あり | `benchmark/recursive_cte/`、`src/execution/operator/join/physical_recursive_cte_key_join.cpp` |
| Collation | あり | `README.md` L18 |
| Friendly SQL (FROM first, GROUP BY ALL 等) | あり | `README.md` L18 が friendly_sql をリンク |
| prepared statement | あり | `src/main/prepared_statement.cpp`, `prepared_statement_data.cpp` |
| マクロ (scalar/table) | あり | `src/function/scalar_macro_function.cpp`, `table_macro_function.cpp`, `macro_function.cpp` |
| PRAGMA / SET | あり | `src/function/pragma_function.cpp`、`src/main/settings/` |
| ビュー・スキーマ・カタログ | あり | `src/catalog/` |
| EXPLAIN / プロファイラ | あり | `src/main/profiler/`, `src/main/query_profiler.cpp` |
| ATTACH / DETACH (複数 DB) | あり | `src/main/attached_database.cpp`, `src/execution/operator/schema/physical_attach.cpp` |
| 暗号化 DB ファイル | あり | `src/common/encryption_state.cpp`, `encryption_key_manager.cpp`, `encryption_functions.cpp` |
| Parquet 暗号化 | あり | `extension/parquet/parquet_crypto.cpp` |

#### 5.2 型システム

[事実] `src/common/types/` に `hugeint.cpp` (128 bit)、`uhugeint.cpp` (256 bit)、`decimal.cpp`、`bignum.cpp`、
`uuid.cpp`、`bit.cpp`、`blob.cpp`、`geometry.cpp` + `geometry_crs.cpp`、`variant/` (VARIANT 型)、
`list_segment.cpp` (LIST)、`string_heap.cpp` / `string_type.cpp` (VARCHAR) が存在。

[事実] `README.md` L18 は "complex types (arrays, structs, maps)" を明記。

[解釈] 分析用途で必要な型はすべて揃っている。ログ/ベンチマークの数値範囲 (ns タイムスタンプの µs 分解能、
巨大なカウント) を HUGEINT/UHUGEINT で受けることができる。SQLite (動的型付け) や PostgreSQL (NUMERIC はあるが
128 bit 整数はない) との差別化点。

#### 5.3 ファイル連携 (Parquet / CSV / JSON / Arrow)

| 形式 | 読み | 書 | 根拠 |
|---|---|---|---|
| Parquet | あり (extension) | あり | `extension/parquet/` (`parquet_reader.cpp`, `parquet_writer.cpp`, `parquet_metadata.cpp`, `zstd_file_system.cpp`) |
| CSV | あり (in-tree) | あり | `src/function/table/read_csv.cpp`, `sniff_csv.cpp`, `table_scan.cpp`, `src/common/csv_writer.cpp` |
| JSON | あり (extension) | あり | `extension/json/` |
| Arrow | あり (in-tree) | あり | `src/common/arrow/`, `src/function/table/arrow.cpp` |
| ADBC | あり (in-tree) | - | `src/common/adbc/` |
| 複数ファイル / glob | あり | - | `src/common/multi_file/`, `src/common/filename_pattern.cpp`, `hive_partitioning.cpp`, `src/function/table/glob.cpp` |
| 圧縮透過 | あり | あり | `src/common/compressed_file_system.cpp`, `gzip_file_system.cpp`, `extension/parquet/zstd_file_system.cpp` |

[事実] `src/storage/magic_bytes.cpp` L17-21 はファイルマジックで `SQLite format 3` / `PAR1` / DuckDB 独自マジックを
識別しており、DuckDB ファイルのヘッダサイズは `FILE_HEADER_SIZE = 4096` (L56)、判定読みサイズは 16 バイト。

[解釈] **「CSV/JSON/Parquet を FROM 句に直接書ける」** ため、LunaLabs の「ベンチマーク結果やログの分析」では
ETL パイプラインを書く必要がない。これが DuckDB 採用の最大の技術的利点 (§8)。

#### 5.4 分析関数・実行基盤

[事実] `src/function/aggregate/`、`src/execution/aggregate_hashtable.cpp`、`radix_partitioned_hashtable.cpp`、
`aggregate_state_spilling.cpp` (外部メモリへのスピル) が存在。

[事実] 結合戦略が豊富: `src/execution/operator/join/` に `physical_hash_join`・`physical_iejoin` (不等値結合)・
`physical_piecewise_merge_join`・`physical_nested_loop_join`・`physical_blockwise_nl_join`・
`physical_asof_join` (時系列の ASOF)・`physical_range_join`・`physical_delim_join`・`physical_positional_join`・
`physical_cross_product`・`physical_left/right_delim_join`。

[事実] 最適化は `src/optimizer/` に **約 60 ファイル**。統計伝播 (`statistics_propagator.cpp`)、
フィルタプッシュダウン (`filter_pushdown.cpp`, `join_filter_pushdown_optimizer.cpp`)、
CTE インライン化 (`cte_inlining.cpp`)、共通集約の再利用 (`aggregate_reuse.cpp`)、
`compressed_materialization/` (圧縮されたままの評価)、`late_materialization.cpp`、`topn_optimizer.cpp`、
`join_order/` (結合順序最適化) など。

[解釈] ASOF join・不等値結合 (IEJoin)・column lifecycle 分析・圧縮材寄せは、ベンチマークの時系列と
実測値の突き合わせ (「ある実行の直近のベースラインは?」) にそのまま使える。独自ラッパーで近似実装すると
大きな工数になるため、engine 機能として利用する価値がある。

#### 5.5 extension 機構

[事実] `extension/README.md` L4-8: extension は (a) 実行バイナリに**静的リンク**する方法と
(b) 動的読み込み (`LOAD` / `INSTALL`) の 2 方式を持つ。

[事実] in-tree の `extension_config.cmake` は `core_functions`・`parquet`・`json`・`icu` を読み込む。
`extension/CMakeLists.txt`・`extension_config.cmake` が個別 extension の build/loadable を切り替える。

[事実] extension は**署名**される。`scripts/verify-extension-signing.sh`、`scripts/compute-extension-hash.sh` が
存在し、`SECURITY.md` L26 は "Core extensions are signed by the DuckDB project" と明記。

[事実] 拡張の読み込み制御は `DISABLE_EXTENSION_LOAD`・`LINK_CORE_EXTENSIONS` オプションと
`src/main/extension_manager.cpp`・`extension_install_info.cpp` で行われる。`autoload` 相当の仕組みも
`extension_callback_manager.cpp` にある。

[解釈] 「必要最小の extension を静的リンクした libduckdb を 1 本ビルドし、ネットワークからの
autoload/INSTALL は無効化」が LunaLabs の堅牢な運用形 (§10.2)。

### 6. 同時実行制御・トランザクション・並列実行・障害復旧

DuckDB は「1 プロセス内のマルチスレッド (MVCC)」と「ファイルロックによるプロセス間排他」の 2 層で同時実行を制御する。ここが採用判断の分岐点になる。

#### 6.1 トランザクションと MVCC

[事実] `src/transaction/` に `transaction_manager.cpp`・`duck_transaction.cpp`・`duck_transaction_manager.cpp`・
`undo_buffer.cpp`・`undo_buffer_allocator.cpp`・`rollback_state.cpp`・`commit_state.cpp`・
`cleanup_state.cpp`・`meta_transaction.cpp`・`transaction_context.cpp`・`wal_write_state.cpp` が存在。

[解釈] undo buffer + rollback/commit state という構成は、**MVCC (undo ベースのロールバック)** を示す。
ただし PostgreSQL のような WAL + クラッシュリカバリ前提の汎用 MVCC とは別物で、分析エンジン向けに簡略化されている。

[事実] 更新の実体は追記型: `src/storage/optimistic_data_writer.cpp`・`local_storage.cpp`・
`src/storage/table/`・`src/common/row_operations/`。DELETE/UPDATE は行グループの version chain による
論理削除 + vacuum (`vacuum_rebuild_indexes` 設定が `database_manager.cpp` L150 に登場)。

[推測] 高頻度の UPDATE/DELETE が続くワークロード (例: ステータス列の繰り返し更新) は Amplification が
大きくなる。LunaLabs の用途 (ログ/ベンチマークの**追記と集計**) では問題になりにくい。

#### 6.2 同時実行制御 — プロセス内とプロセス間

[事実] プロセス内: `src/main/connection_manager.cpp`・`client_context.cpp`・`database_manager.cpp` により
1 つの Database に複数 Connection を張れる。`database_manager.cpp` L133-139 は同一パスを
read-only / read-write で再 ATTACH すると `BinderException` を投げる (L138: "already attached in %s mode,
cannot re-attach in %s mode")。

[事実] プロセス間: `src/common/local_file_system.cpp` L287-348 の `TryAcquireFileLock()` が
**fcntl の advisory lock** を張る。`FileLockType::READ_LOCK` → `F_RDLCK`、`WRITE_LOCK` → `F_WRLCK`、
`F_SETLK` (非ブロッキング)。失敗時は `F_GETLK` で保持者 PID を取得して
"Lock is already held in current process, likely another DuckDB instance" / "Conflicting lock is held in <process>"
というメッセージを組み立て、read-only でも開ける場合のヒントを出す (L334-341)。

[事実] エラーメッセージの末尾 (L345) は `https://duckdb.org/docs/current/connect/concurrency` を案内する。
read-only で開いた場合のロックは shared なので**複数プロセスの同時読み取りは可能**。

[解釈] これは DuckDB の最重要運用制約: **書き込めるプロセスは同時に 1 つだけ**。
LunaLabs が「複数エージェントが同じ DB ファイルに同時書き込み」する設計にしてはならない。
読み取りは並行できるので、**ライタは 1 本の常駐プロセス (またはキュー) に集約し、読み手は read-only で開く** か、
Parquet ファイルに書き出して各プロセスが読み取る形にする (§10.2)。

#### 6.3 並列実行

[事実] `src/parallel/` に `task_scheduler.cpp`・`task_scheduler_pool.cpp`・`task_scheduler_queue.cpp`・
`pipeline_executor.cpp`・`pipeline.cpp`・`meta_pipeline.cpp`・`executor_task.cpp`・`event.cpp`・
`interrupt.cpp` (クエリ割り込み)・`progress_verifier.cpp`・`async_result.cpp`・`thread_context.cpp` が存在。

[事実] 設定は `src/main/settings/custom_settings.cpp`: `threads` (L1663-1686, `SetThreads()` を呼ぶ)、
`external_threads` (L1006-1010, "The number of external threads that work on DuckDB tasks")、
`async_threads` (L1701-1726)、`pin_threads` (L281、Linux のみ既定 auto)。`maximum_threads` の既定は
`config.hpp` L102 で `DConstants::INVALID_INDEX` (= システムのコア数)。

[事実] `preserve_insertion_order` (`settings.hpp` L2199) と `CMakeLists.txt` L605 の
`DISABLE_THREADS` ("Disable support for multi-threading") があり、順序保証と並列性をトレードオフできる。

[事実] **「morsel」という語は src の C++ ソースに 1 件も存在しない** (repo 全体でも
`test/sql/storage/checkpoint_exactly_morsel_size.test_slow` の 3 行のみ)。
つまり依頼説明にあった「morsel 駆動」の用語は 2.0 dev ブランチでは使われていない。

[解釈] 古典的な DuckDB の说明にある morsel-driven adaptive parallelism は、現在は
task scheduler + pipeline (+ vector/chunk 単位の処理) として再構成されていると読める。
並列モデルの詳細は解析タスク OSS3-013 の対象なので、ここでは「設定として threads/external_threads/async_threads/
pin_threads/preserve_insertion_order を持ち、event/pipeline ベースのスケジューラを持つ」事実だけを記録する。

[推測] Raspberry Pi 4 (4 コア Cortex-A72) では `threads` を 2〜4 に抑えるのが適切と考えるが、
本タスクはビルド・実行が対象外なので未実測 (§確信度)。

#### 6.4 障害復旧 (WAL / checkpoint)

[事実] WAL 実装: `src/storage/write_ahead_log.cpp`・`wal_replay.cpp`・`src/transaction/wal_write_state.cpp`。
checkpoint: `src/storage/checkpoint_manager.cpp`・`src/storage/checkpoint/`・`src/storage/single_file_block_manager.cpp`・
`standard_buffer_manager.cpp`・`partial_block_manager.cpp`。

[事実] 自動 checkpoint の閾値は `config.hpp` L90 の `checkpoint_wal_size = 1 << 24` つまり **16 MiB**。
`storage_manager.cpp` L785-786 は WAL サイズ > 0 または `force_checkpoint` で checkpoint を実行し、
L869-871 は `expected_wal_size > config.checkpoint_wal_size` を満たすと checkpoint する。
手動は `src/function/table/checkpoint.cpp` (`CHECKPOINT` 文)。

[事実] ストレージの実体は row group 単位: `storage_info.hpp` L26 `DEFAULT_ROW_GROUP_SIZE = 122880` 行、
L58 `MAX_ROW_GROUP_SIZE = 1 << 30`、L56 `FILE_HEADER_SIZE = 4096`。
`version_map.json` と `storage_compatibility.cpp` はストレージバージョンの一覧と後方/前方互換の管理。

[事実] 外部メモリ: `temporary_file_manager.cpp`・`temporary_memory_manager.cpp`・
`src/main/settings/custom_settings.cpp` の `temp_directory` (L1588-1600)・`max_temp_directory_size` (L1979-1981)・
`operator_memory_limit` (L2043)・`aggregate_state_spilling.cpp`。

[解釈] 障害復旧モデルは **WAL + checkpoint** の標準形。ただし組み込み分析エンジンの性格上、
「DB ファイルが壊れたら作り直す」運用が現実的。LunaLabs では **分析結果の正 (source of truth) は
Parquet/生ログ側に置き、DuckDB ファイルは派生キャッシュ/マテリアライズ先** と見なすのが安全 (§8.4・§11)。

### 7. 運用負荷 (ビルド規模・メモリ/ディスク・RPi4 適性)

本タスクはビルド・実行が対象外であるため、CMake の要件・既定値・CI 対象構成・設定項目から運用負荷を推定する。実測値は含まない。

#### 7.1 ビルド規模

[事実] `README.md` L45: 開発には CMake・Python 3・C++17 準拠コンパイラが必要。`make` でビルド、
`make debug` / `make release` / `make unit` / `make allunit` / `BUILD_BENCHMARK=1` 等のターゲットがある
(`Makefile` L1: `.PHONY: all opt unit clean debug release test unittest allunit benchmark docs doxygen format sqlite smoke runnertests ...`)。

[事実] `CMakeLists.txt` L1: `cmake_minimum_required(VERSION 3.14...3.29)`。L71-75: `CMAKE_CXX_STANDARD` 既定 **17**
(許容は 17/20/23/26)。L78: `CMAKE_POSITION_INDEPENDENT_CODE ON`。

[事実] L80: MSVC は `MultiThreaded` (静的ランタイム) を既定にする。L82-95: `ccache` / `sccache` を自動検出して
コンパイラランチャーに使う。L215: unity build は既定有効 (`DISABLE_UNITY` で無効化)。

[事実] 既定オプション (CMakeLists.txt): `BUILD_SHELL` TRUE・`BUILD_MAIN_DUCKDB_LIBRARY` TRUE・
`BUILD_UNITTESTS` TRUE・`ENABLE_JEMALLOC` TRUE (L719-721、対応プラットフォームのみ)・
`OVERRIDE_NEW_DELETE` FALSE・`DUCKDB_OPTIMIZATION_PROFILE` = CLI (L714-716)。

[事実] clone 全体のディスク使用量は **371.9 MB / 16,469 ファイル** (実測)。packfile は 107.5 MB (shallow)。
GitHub API の repo size は 534,465 KB。

[推測] ソースからのフルビルドは、unity build と multicore があっても数十分〜数時間規模と見込まれる
(本タスクはビルドが対象外のため未実測)。LunaLabs が**ソースビルドを常用する設計にしてはならない**。
公式の事前ビルド済み libduckdb / CLI / Python wheel を使うのが運用負荷の観点から正しい。

[推測] C++17・CMake 3.14〜3.29 と要件が軽いため、LunaLabs の Windows 11 開発機・RPi4 (Ubuntu 24.04) いずれでも
ビルドは通るはず。ただし RPi4 での常用ビルドは現実的でない (時間とメモリ)。

#### 7.2 メモリ / ディスク

[事実] メモリ上限の既定: `config.cpp` L620-625 は `maximum_memory` が既定のままなら
`options.maximum_memory = memory * 8 / 10` (RSS の **80%**) を設定する。`config.hpp` L98 は
`maximum_memory = INVALID_INDEX` (未設定時は実行時に解決)。

[事実] 上限超過時は `temp_directory` へのスピル (`temporary_file_manager.cpp`)、
`operator_memory_limit`・`aggregate_state_spilling.cpp`・`max_temp_directory_size` で制御する。

[事実] 割り当て戦略: `src/common/allocator/`・`arena_allocator.cpp`・`block_allocator.cpp`・
`src/storage/buffer/` があり、`allocator_background_threads` 設定 (`settings.hpp` L137-138) も存在。
jemalloc は既定で有効 (対応プラットフォームのみ)。

[解釈] メモリ管理は「上限を決めて、溢れたらディスクに落とす」モデル。RAII/vectorized 実行と併せて
予測可能性が高い。RPi4 (4 GB) では既定の 80% = 約 3.2 GB を取りにいくため、
**明示的に `memory_limit` を設定 (例: 1〜2 GB) し、`temp_directory` を十分な空きのあるパスに切る** こと。

#### 7.3 Raspberry Pi 4 (4 GB) への組み込み適性

[事実] CI は `linux_arm64`・`linux_arm64_musl` を明示 (`Main.yml` L61, L121, L216) し、
`Android.yml` も存在。したがって aarch64 は公式にビルド・テストされる対象アーキテクチャ。

[事実] 実行時の並列度・メモリ・スピルはすべて設定で制御可能 (§6.3・§7.2)。`DISABLE_THREADS` で
シングルスレッドビルドも可能。

[推測] 「ログ/CSV を読んで GROUP BY する」程度のワークロードなら RPi4 で十分実用的と考える。
根拠は (a) 組み込みエンジン設計 (プロセス内、オンディスク I/O はローカルファイルのみ)、
(b) arm64 の公式 CI、(c) 設定によるリソース制限。ただし**実測は行っていない** (本タスクはビルド・実行が対象外)。

[懸念/推測] 4 GB かつ microSD の I/O 性能を前提にするなら、大規模 Parquet スキャンは時間がかかる。
`temp_directory` を microSD に置くと寿命と速度の両面で不利。USB-SSD へ向けるべき。

[事実] 実機構成 (AGENTS.md 環境節): 実機 = Raspberry Pi 4 4GB / Ubuntu 24.04.5 LTS aarch64 /
hostname alice-server / 192.168.0.14。LunaLabs のホスト環境として整合する。

### 8. LunaLabs での用途適合性 (catalog §3: ベンチマーク結果やログの分析)

[事実] 出典: `agents/docs/LunaLabs-Popular-OSS-Catalog.md` §3 データベース・ストレージ。
DuckDB の行は「分析処理に強い組み込み型DB / ベンチマーク結果やログの分析」。

#### 8.1 適合点

[事実] `README.md` L30-35: `SELECT * FROM 'myfile.csv';` および `SELECT * FROM 'myfile.parquet';` が
そのまま動作する (Data Import 節)。§5.3 のとおり CSV/JSON/Parquet/Arrow の読み書きが in-tree/OOTE で揃う。

[解釈] LunaLabs のベンチマーク結果 (CSV/JSONL) と実行ログを、変換スクリプトを書かずに SQL で直接集計できる。
「ツール群の自己完結」(LunaLabs 規約) の観点では、Python + pandas を介さず
CLI 1 本で集計・集約・レポート出力まで到達できる。

#### 8.2 具体的なユースケース mapping

| LunaLabs の作業 | DuckDB の機能 | 根拠 |
|---|---|---|
| ベンチ結果の CSV/JSONL 取り込み | `read_csv` (auto detect/sniff) | `src/function/table/read_csv.cpp`, `sniff_csv.cpp` |
| 実行時間・メモリのパーセンタイル | ウィンドウ関数 + 集約 | `src/function/window/` |
| 逐次実行の前回比 (ASOF) | `physical_asof_join` | `src/execution/operator/join/physical_asof_join.cpp` |
| 複数 JSONL を 1 テーブルに | `multi_file` + hive partitioning | `src/common/multi_file/`, `hive_partitioning.cpp` |
| 集計結果の共有形式化 | `COPY TO ... (FORMAT PARQUET)` | `extension/parquet/parquet_writer.cpp` |
| ログの正規表現抽出 | re2 | `third_party/re2`, `src/common/re2_regex.cpp` |
| 大文字小文字/Unicode 正規化 | ICU | `extension/icu` |
| 結果の差分比較 | EXCEPT / 外部結合 / hash join | `src/execution/operator/join/` |
| Python 分析 (LunaLabs 側が Python を使う場合) | Arrow ゼロコピー | `src/common/arrow/`, `duckdb-python` (別 repo) |
| ADBC 経由の標準接続 | in-tree ADBC | `src/common/adbc/` |

#### 8.3 非適合・注意点

[懸念] **単一ライタ** (§6.2)。LunaLabs は Supervisor + 10〜30 作業エージェントの構造なので、
「全エージェントが 1 つの .duckdb に書く」は不可。書くのは 1 プロセスに集約する。

[懸念] DB は組み込みであり**サーバとして待ち受けない**。LunaLabs 内の「分析用の中央 DB」として
HTTP/SQL で複数ホストから叩く用途 (例: WebUI からアドホククエリ) には向かない。
その用途は PostgreSQL 側 (§9)。

[懸念] `SECURITY.md` L8: "DuckDB is an embedded engine: it runs in the host process, with the privileges of that
process. It has no internal privilege boundary and no notion of an untrusted user inside the engine."
L12: "Executing untrusted SQL is therefore unsafe by design"。LunaLabs の**作業エージェントが推論した SQL を
そのまま実行する場合、その SQL はファイル読み書き・ネットワーク・extension 読み込みができるコードと等価**。

#### 8.4 推奨する LunaLabs 内での位置づけ

[解釈] DuckDB は LunaLabs において「**永続的な正データの置き場所**」ではなく
「**分析・集計のための組み込みクエリエンジン**」として使うのが最適。

- 正 (source of truth): 生ログ・Parquet・設定 (ファイルシステム上、または SQLite/RocksDB 側)
- 分析: DuckDB (必要なときに読み込み、集計し、結果を Parquet/Markdown に書き出す)
- 集計の常駐キャッシュとして .duckdb を 1 本持ち、**書き込みは単一プロセス**、読み出しは read-only

この切り方なら §6.2 の単一ライタ制約も §6.4 のクラッシュ耐性の弱さも問題にならない。

### 9. 形態 (埋め込み libduckdb・CLI・Python/R 連携)

DuckDB は同一エンジンを複数の配布形態で提供する。LunaLabs から使える形態は 4 系統ある。

#### 9.1 埋め込み (libduckdb)

[事実] `CMakeLists.txt` L595: `BUILD_MAIN_DUCKDB_LIBRARY` 既定 TRUE。`DuckDBConfig.cmake.in` が
インストールされる CMake パッケージ設定。`SET_DUCKDB_LIBRARY_VERSION` (L724-727) で共有ライブラリの
バージョンニングを制御。

[事実] `scripts/amalgamation.py` が存在 (`duckdb.h` + `duckdb.cpp` の単一ファイル生成)。
これは「ビルドシステム無しで libduckdb を組み込みたい」場合の公式経路。

[事実] C API は **v1 と v2 の 2 系統**: `src/main/capi/v1/` と `src/main/capi/v2/`。
`capi_v1_regen.sh`・`capi_v2_regen.sh`・`api_spec/` が API 定義から生成する仕組み。
`src/include/duckdb_v2.h` に v2 の宣言があり (L2385 や L3294 を確認)、v2 には open file options・
access mode・`enable_external_access` 等が含まれる。

[事実] C++ 埋め込みヘッダー: `src/include/duckdb/main/database.hpp`・`connection.hpp`・`appender.hpp`・
`config.hpp`・`client_context.hpp`・`prepared_statement.hpp`・`query_result.hpp`・
`query_result_stream.hpp`・`relation.hpp`。Appender (`src/main/appender.cpp`) は高速 bulk insert の入口。

[解釈] LunaLabs が Rust / Go / C / C++ 自前実装に組み込む場合:
(a) `libduckdb` の共有/静的ライブラリをリンク、(b) amalgamation を自前ビルドに同梱、
(c) C API v1 (安定) 経由。**C API v2 は進化中なので、当面は v1 を使い、v2 は注視** が無難。

#### 9.2 CLI

[事実] `tools/shell/` に `shell.cpp`・`shell_main.cpp`・`shell_command_line_option.cpp`・
`shell_renderer.cpp`・`shell_render_table_metadata.cpp`・`shell_highlight.cpp`・`shell_prompt.cpp`・
`shell_progress_bar.cpp`・`shell_profiler_renderer.cpp`・`linenoise/` (行編集)・`shell_manual.cpp` (組み込み manual) がある。

[事実] `shell_command_line_option.cpp` L397 `{"readonly", ...}` と L399 `{"safe", ... "enable safe-mode"}`。
`shell.cpp` L1831-1832 / L1993-1994 は safe mode で `.import` と `.open` を拒否する。

[解釈] CLI は「シェル芸で分析」に使える。`-readonly` は §6.2 の並行読み取りと相性が良い。
`-safe` は LunaLabs の**エージェントがSQLを実行する場面の防御層**として有用 (§10.3)。

#### 9.3 Python / R / 他言語連携

[事実] 本 repo には **Python パッケージも R パッケージも同梱されていない**。
`tools/pythonpkg` は存在しない。`.github/ISSUE_TEMPLATE/bug_report.yml` L12 が列挙するのは別 repo の clients:
Go (`duckdb-go`)・Java/JDBC (`duckdb-java`)・Node.js (`duckdb-node-neo`)・ODBC (`duckdb-odbc`)・
Python (`duckdb-python`)・R (`duckdb-r`)・Rust (`duckdb-rs`)・Wasm (`duckdb-wasm`)。

[事実] `README.md` L20 は "has clients for Python, R, Java, Wasm, etc., with deep integrations with packages
such as pandas and dplyr" と説明。`test/arrow/arrow_dictionary_sentinel.cpp` L31 が `duckdb-python` の
issue を参照しており、`src/function/table/arrow.cpp` L315 も duckdb-python の issue を参照。

[事実] Swift は **in-tree** (`tools/swift/`, `Swift.yml`・`SwiftRelease.yml` の CI を持つ)。
`tools/cpp/` は C++ サンプル・パッケージ雛形。

[解釈] Python/R は PyPI/CRAN のパッケージとして別途導入。これらはバージョンが libduckdb と
切り離されているため、**LunaLabs は「libduckdb のバージョン」と「Python クライアントのバージョン」を
対で管理**する必要がある (§11 リスク)。

### 10. 結論: 採択推奨とその理由・リスク

以上の評価から、DuckDB は「公式ライブラリの採用 + LunaLabs 側の薄いラッパー」として推奨する。以下に判定・推奨構成・リスクを示す。

#### 10.1 推奨判定

**推奨: 採用 (adopt) — 公式の libduckdb / CLI / Python クライアントをそのまま利用する。ラッパーは薄く。fork も clean-room 再実装も行わない。**

判定の根拠 (5 段階選択肢との突き合わせ):

| 選択肢 | 判定 | 理由 |
|---|---|---|
| 採用 (adopt) | **推奨** | MIT + 依存すべて permissive。機能が catalog §3 の要件を満たす。arm64 公式 CI。 |
| ラッパー (wrap) | 推奨 (採用と併用) | LunaLabs 側に薄いラッパー (設定テンプレート・read-only 接続・safe モード強制・Parquet 出力) を持つ。 |
| フォーク (fork) | 非推奨 | フォークを維持する動機がない。ライセンスは制約なし、変更の摩擦は小さい。 |
| clean-room 再実装 | 非推奨 | SQL エンジン (パーサー・最適化器・ウィンドウ・結合戦略・Parquet 読み書き) を再実装する工数が LunaLabs の規模に対し不均衡。 |
| 不採用 (reject) | 非推奨 | 代替 (pandas スクリプト・SQLite + 手作業) は集計性能と SQL 機能で劣る。 |

[解釈] したがって「**採用 + 薄いラッパー**」。フォークするのは (a) どうしても必要になった軽微な修正、
(b) arm64 向けの静的ビルド設定、程度にとどめる。

#### 10.2 推奨構成 (LunaLabs 向け)

1. **埋め込み形態**: libduckdb を共有/静的ライブラリとして利用。ビルドは公式の事前ビルド済みを基本とし、
   どうしても必要なときだけ amalgamation かソースビルド (§7.1・§9.1)。
2. **extension**: `parquet`・`json`・`icu` (+ 必要なら `core_functions`) のみ**静的リンク**。
   ネットワークからの自動読み込み・`INSTALL` は無効化 (`DISABLE_EXTENSION_LOAD` / `extension_manager`)。
3. **書き込み競合**: .duckdb への書き込みは**単一プロセス**に集約。他プロセスは `access_mode=READ_ONLY`
   または CLI の `-readonly` (§6.2)。
4. **データの正**: .duckdb は派生キャッシュ扱い。正は Parquet/生ログ側 (§8.4)。
5. **リソース**: `memory_limit` を明示設定 (RPi4 では 1〜2 GB)、`temp_directory` は高速・十分な空きのパスに
   (`max_temp_directory_size` も設定)、`threads` はコア数に応じて調整 (§6.3・§7.2・§7.3)。
6. **バックアップ**: WAL (16 MiB) と checkpoint に頼らず、分析結果は Parquet に書き出して
   そちらを保全する方が単純で堅い (§6.4)。
7. **バージョン**: 導入当初は安定系列 (1.5.x) を pinned。2.0 は正式版・storage 互換の方針が固まってから。

#### 10.3 リスクと軽減策

| リスク | 根拠 | 軽減策 |
|---|---|---|
| 単一ライタ制約 | `local_file_system.cpp` L287-348 (fcntl F_WRLCK) | ライタを 1 プロセス化、読みは read-only、結果は Parquet 化 |
| 組み込みのため権限境界なし | `SECURITY.md` L8-16 | `enable_external_access=false`・`allowed_directories`・`allowed_paths`・`disabled_filesystems`・`lock_configuration`、CLI は `-safe` |
| untrusted SQL は危険 | `SECURITY.md` L12-16 | エージェント生成 SQL は OS サンドボックス内で実行、または SQL をテンプレート化して人間/機械レビュー |
| 悪意あるデータファイル | `SECURITY.md` L20-22 | 信頼できない書き手のファイルは開かない。開く場合は隔離プロセス |
| extension はネイティブコード | `SECURITY.md` L24-26 | 静的リンク + autoload 無効 + 署名検証 |
| 2.0 dev の仕様変動 | clone は v2.0-cyanoptera trunk | 安定系列で運用、2.0 は正式版まで様子見 |
| ストレージ形式の互換 | `storage_compatibility.cpp`, `version_map.json` | バージョンアップ前に BWC テスト (`scripts/test_storage_compatibility.py`) |
| libduckdb とクライアントの版番号の非対称 | §9.3 (clients は別 repo) | バージョンを対で pin、CI で実データ読み取りを検証 |
| upstream への自動 PR 禁止 | `AI_POLICY.md` L26-27 | 修正はローカル/フォークで保持、PR は人間が執筆 |
| C++ 巨大コードの監査コスト | §4.4 (src cpp+hpp で約 65.6 万行) | 独自監査は行わない。公開 CVE・セキュリティアドバイザリ追従と隔離で対応 |

#### 10.4 セキュリティ関連の補足 (CVE)

[事実] `SECURITY.md` L51-57 は GitHub の security reporting tool を使い、実案件があれば CVE を要求するとある。
L53 の例として `GHSA-vmp8-hg63-v2hp` (暗号関数の戻り値未検証) が挙がっている。

[未検証] 具体的な CVE 件数・現行バージョンの脆弱性ステータスは本タスクでは取得していない
(対象は clone の読み取りが中心)。次アクションに挙げる。

### 11. PostgreSQL / SQLite / RocksDB との住み分け (簡潔な示唆)

[解釈] catalog §3 の 4 候補 (PostgreSQL / SQLite / RocksDB / DuckDB) は**相互に排他ではない**。
LunaLabs は §6.8 の方針 (1 つに統一する必要はない) を活かし、次の住み分けが自然。

| 観点 | PostgreSQL | SQLite | RocksDB | DuckDB |
|---|---|---|---|---|
| 型 | サーバ (待ち受け) | 組み込み (単一ファイル) | 組み込み (ライブラリ) | 組み込み (プロセス内) |
| モデル | 行ストア・関係 | 行ストア・関係 | KV (LSM) | **列ストア・関係 (分析)** |
| 得意 | 同時書き込み多数・正データ | 小規模組み込み・可搬性 | 高書き込み・KV アクセス | **スキャン・集計・結合** |
| 不得手 | 重い (RPi 4 では过重) | 分析性能・並列 | KV 以外は自前実装 | **単一ライタ・サーバ機能なし** |
| LunaLabs での役割 | 中央の永続データ / WebUI の問い合わせ先 | 単一ノードのアカウント・チャット・一般データ | ストレージサービス・データ層の KV | **ベンチマーク結果・ログの分析** |

[解釈] 具体的な線引き:

- **PostgreSQL** = 書き込みが並行する「正データ」と、中央の問い合わせ窓口。DuckDB はここを受け持てない
  (サーバとして待ち受けない、単一ライタ)。
- **SQLite** = 可搬性重視の小規模データ。ただし**分析**が必要になったら DuckDB に移す方が速い。
  `sqlite_scanner` (OOTE) で SQLite ファイルを直接読めるため、移行は読める状態から始められる。
  ※ `src/storage/magic_bytes.cpp` L17 は SQLite マジックを識別する (extension 経由の attach 用)。
- **RocksDB** = キー・バリュー中心のデータ層。関係モデル・SQL が要る領域とは別。
  DuckDB のストレージは分析用の列フォーマットであり、RocksDB の代替ではない。
- **DuckDB** = 「すでにファイル (CSV/JSON/Parquet) になっているデータを、SQL で切る」用途に特化。
  正データの置き場所ではない (§8.4)。

[懸念] 同じ .duckdb ファイルを SQLite 的に「各エージェントが好き勝手に触る」使い方をすると
§6.2 のライタ制約で失敗する。住み分けの規則は LunaLabs 側の規約 (どのエージェントが書くか) として明文化すること。

## 出典 (URL・commit・ファイルパス)

すべて読み取りのみ。git コマンドは使用せず、`.git` 配下のファイル直接読み取りと GitHub API (読み取り) で補った。加工・複製は行っていない。

### ローカル clone (読み取り専用)

- clone 元: `https://github.com/duckdb/duckdb`
- ローカルパス: `C:\Users\neko-\AppData\Local\Temp\opencode\oss-duckdb`
- ブランチ: `v2.0-cyanoptera` / HEAD: `6b6099a3e9787f1b32c59fab61fcdd1d3bc835cd`
- clone 日時: reflog により 2026-10-09T21:41:14Z (shallow clone)
- 規模: 371.9 MB / 16,469 ファイル (実測)、packfile 107.5 MB

### ローカルで参照した一次ファイル

| パス (clone 相対) | 用途 |
|---|---|
| `LICENSE` | MIT ライセンス本文 (Copyright 2018-2026 Stichting DuckDB Foundation) |
| `scripts/ci/release_version.txt` | バージョン `2.0` |
| `CMakeLists.txt` (L1, L60-80, L184-340, L595-727) | CMake/C++要件、ビルドオプション |
| `Makefile` (L1-60) | ビルドターゲット、並列ビルド設定 |
| `README.md` (L16-51) | 製品概要・データインポート・開発要件 |
| `SECURITY.md` (L1-62) | セキュリティモデル・scope・supported versions・報告手順 |
| `AI_POLICY.md` (L1-40) | 自律エージェントの contribution 禁止 |
| `AGENTS.md`, `CLAUDE.md` | エージェント向け案内の存在確認 |
| `src/storage/storage_info.hpp` (L26, L56-58) | row group 122,880 / header 4096 / max row group |
| `src/include/duckdb/main/config.hpp` (L90-102) | checkpoint_wal_size 16 MiB、memory/threads 既定 |
| `src/main/config.cpp` (L620-625, L691) | メモリ上限 80% 解決 |
| `src/common/local_file_system.cpp` (L287-348) | fcntl プロセス間ファイルロック |
| `src/main/database_manager.cpp` (L93-225) | ATTACH の追跡・read-only/read-write 競合検出 |
| `src/storage/write_ahead_log.cpp`, `wal_replay.cpp`, `checkpoint_manager.cpp`, `storage_manager.cpp` (L785-871) | WAL・checkpoint |
| `src/storage/magic_bytes.cpp` (L12-27) | ファイル種別判定 (DuckDB/SQLite/Parquet) |
| `src/common/settings`... `src/main/settings/settings.hpp`, `custom_settings.cpp` | threads / external_threads / async_threads / temp_directory / operator_memory_limit 等 |
| `src/function/window/`, `src/function/table/`, `src/function/scalar/`, `src/function/aggregate/` | ウィンドウ・テーブル関数・スカラー・集約 |
| `src/execution/operator/join/` (17 ファイル) | 結合戦略の一覧 |
| `src/optimizer/` (約 60 ファイル) | 最適化ルール |
| `src/parallel/` (21 ファイル) | タスクスケジューラ・パイプライン |
| `src/transaction/` (11 ファイル) | MVCC・undo buffer・WAL 書き込み状態 |
| `src/main/capi/v1/`, `src/main/capi/v2/`, `src/include/duckdb_v2.h` | C API v1/v2 |
| `scripts/amalgamation.py` | 単一ファイル libduckdb 生成 |
| `src/common/encryption*.cpp`, `extension/parquet/parquet_crypto.cpp` | DB/Parquet 暗号化 |
| `extension/extension_config.cmake` (L11-17), `extension/README.md` (L4-31) | extension の in-tree/OOTE 分類 |
| `.github/config/{core,cloud,search,scanner}.cmake` | OOTE 16 種の列挙 |
| `.github/workflows/` (33 ファイル) + `Main.yml` (L61, L121, L216) | CI 対象 arch (arm64/musl/wasm/Windows/macOS/Android) |
| `tools/shell/` (`shell_command_line_option.cpp` L397-399, `shell.cpp` L1831) | CLI の `-readonly` / `-safe` |
| `third_party/*/LICENSE` ほか 33 ディレクトリ | 依存ライセンスの分類 |
| `test/**` (`.test` 5,319 ファイル / `.test_slow` 810 ファイル) | テスト資産規模 |
| `.git/HEAD`, `.git/refs/heads/v2.0-cyanoptera`, `.git/packed-refs`, `.git/logs/HEAD`, `.git/shallow` | commit 特定 (git コマンド不使用) |
| `.git/objects/pack/pack-be08c94d47df16d48bfff3bcc3e1d0cd84cdfdcf.{idx,pack}` | HEAD commit の直接読み出し (commit 6b6099a3) |

### Web (GitHub API、2026-10-11 取得、読み取りのみ)

- `https://api.github.com/repos/duckdb/duckdb`
- `https://api.github.com/repos/duckdb/duckdb/releases?per_page=30`
- `https://api.github.com/repos/duckdb/duckdb/contributors?per_page=100` (page 1, page 8, page 9)

### LunaLabs 側

- `agents/docs/LunaLabs-Popular-OSS-Catalog.md` §3 (L35-45), §6 (L75-98), §7 (L89-97)
- `dev/oss3/README.md` (L1-20)
- `agents/docs/LunaLabs-Agent-Supervisor-Operations.md` (親方針、参照)
- `AGENTS.md` 環境節 (Windows 11 / Raspberry Pi 4 4GB / Ubuntu 24.04 aarch64)

## 確信度 (high/medium/low) と未検証事項

評価の確実性を観点別に示し、未検証事項を列挙する。ビルド・実行が対象外である点が確信度の下限を決めている。

### 確信度

| 観点 | 確信度 | 理由 |
|---|---|---|
| ライセンス (MIT + 依存 permissive) | **high** | `LICENSE` 実物と GitHub API の SPDX が一致、依存 33 ディレクトリを実走査 |
| 保守状況 (頻度・規模・コントリビュータ) | **high** | releases 30 件・contributors・repo メトリクスを API で取得 |
| 機能の存在 | **high** | ファイル/ディレクトリ/設定の一次資料で確認 |
| 同時実行制御 (単一ライタ・read-only 並行) | **high** | `local_file_system.cpp` の fcntl 実装を直接読んだ |
| 並列実行の内部モデル | **low** | "morsel" 語が消えていることの解釈が推測。詳細は OSS3-013 の担当 |
| 運用負荷 (ビルド時間・RPi4 実性能) | **low** | 本タスクはビルド・実行が対象外。要件・設定からの推定のみ |
| LunaLabs 適合性 | **medium-high** | 機能適合は high、実データでの性能・運用は未実測 |
| 住み分けの提案 | **medium** | 各 OSS の一次資料を本タスクでは参照していない (DuckDB 中心の評価) |

### 未検証事項

1. **ビルド時間・生成物サイズ・RPi4 実性能** — 対象外のため未実施。実測が必要。
2. **2.0 正式版のリリース時期・破壊的変更** — trunk 観察のみ。CHANGELOG/リリースノートの確認が必要。
3. **CVE / セキュリティアドバイザリの現行ステータス** — 未取得。
4. **OOTE 16 種の個別ライセンス** — 別 repo のため未確認 (特に `httpfs`, `aws`, `sqlite_scanner`)。
5. **`sqlite3_api_wrapper` の所在** — `BUILD_SHELL` オプションの説明文にあるが、clone 内に
   `tools/sqlite3_api_wrapper/` は発見できなかった (`.github/workflows/lcov_exclude` L5 にはパスが残っている)。
   2.0 dev で移動/削除された可能性。未検証。
6. **Python/R クライアントバージョンと libduckdb の対応表** — 別 repo のため未確認。
7. **arm64 向け公式バイナリの有無** — CI が arm64 を回していることは確認したが、
   配布物 (wheel/CLI/static lib) の arm64 提供有無は未確認。
8. **ストレージ形式の後方/前方互換の詳細** — `storage_compatibility.cpp` と `version_map.json` の存在のみ確認。
   具体の互換範囲は未調査。
9. **内部実装の詳細 (パイプライン/ベクター/並列)** — 解析タスク OSS3-013 の担当。本レポートは外在的事実のみ。
10. **実ベンチマーク (TPCH 等) の数値** — clone 内に `benchmark/` と `extension/tpch/`・`tpcds/`・
    `benchmark/aoc24/` があるが、実行は対象外。

### 事実と推測の区別について

[事実] と明記した箇所は、ローカル clone のファイル内容・GitHub API の応答・実測カウントに基づく。
[推測] / [解釈] / [懸念] と明記した箇所は、それらからの論理的推論であり、実測や追加調査で反証されうる。
両者を本文中で明示的に分離した。依頼事項 9 項目すべてに対する記述を含む。

## 次アクション

Supervisor (shinonome v1) が判断・投入できる単位に分割した次アクションを示す。実機接続を伴うものは Supervisor の許可後に行う。

### 即座 (Supervisor 判断用)

1. `agents/oss3/OSS-REGISTER.md` (または親方針 §7 の台帳) に本結果を記録: URL・バージョン (v2.0.0-dev / 6b6099a3)・
   ライセンス (MIT)・用途 (ベンチマーク結果・ログの分析)・確認日 (2026-10-10/11)・採否 (採用+ラッパー)・
   根拠 (本レポート §10.1)。
2. **1.5.x と 2.0 のどちらを基準にするか**を LunaLabs 側で決定。2.0 正式版の破壊的変更が固まるまでは 1.5.x 推奨。

### 短期 (実測・検証)

3. LunaLabs の実ログ/ベンチマーク CSV/JSONL を用意し、DuckDB CLI (または Python クライアント) で
   取り込み→集計→Parquet 出力までを試す (所要 1〜2 時間規模)。
4. Raspberry Pi 4 実機 (alice-server) で同一クエリを実行し、所要時間・メモリ・`temp_directory` の使用量を計測。
   ※ 実機接続は Supervisor の許可を得てから。本 subagent は接続しない。
5. 単一ライタ制約の検証: 2 プロセスから書き込みを試し、エラーメッセージと read-only フォールバックの挙動を確認。
6. OSS3-013 (内部実装の解析タスク) と知見を統合し、並列実行モデルの用語 (morsel → task scheduler/pipeline) を確定。

### 中期 (運用の整備)

7. LunaLabs 標準の DuckDB 設定テンプレートを作る: `memory_limit` / `temp_directory` /
   `max_temp_directory_size` / `threads` / `access_mode=READ_ONLY` / extension 無効化。
8. エージェントが生成した SQL を実行する場のサンドボックス方針を決める (`SECURITY.md` L16 は OS レベルの
   サンドボックスを推奨)。最低限、`enable_external_access=false`・`allowed_directories`・`-safe` を適用。
9. 分析結果を Parquet に書き出す運用 (正データの保全・バックアップ) を LunaLabs の規約に追加。
10. OOTE (特に `sqlite_scanner` / `postgres_scanner` / `httpfs`) の採用可否とライセンス確認。
11. CVE/セキュリティアドバイザリの定期監視を設定 (DuckDB Foundation の advisory と distro パッチ)。

### 見送りの判断材料

12. fork / clean-room を選ぶべきでない理由 (§10.1) を OSS-REGISTER に明記し、再検討は
    (a) ライセンス変更、(b) arm64 対応の撤回、(c) 重大なセキュリティ事象、のいずれかが起きた場合に限定する。

