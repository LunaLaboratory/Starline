# 14-rust-bench-compare

- カテゴリ: C
- 対象: criterion (bheisler/criterion.rs + 移管先 criterion-rs/criterion.rs) / divan (nvzqz/divan) / iai (bheisler/iai)
- 実施日: 2026/10/11
- 実行者: subagent-C-oss14 (Supervisor [kagerou] 配下・カテゴリ C・6回目の投入。過去5回は未作成で終了)

## 要約 (3行以内)

3候補を一次資料 (GitHub raw / GitHub API / crates.io API / 公式 README・CHANGELOG・ソース) で比較した。統計の質と回帰検出の自動判定では criterion が頭1つ抜けている (bootstrap CI + Welch t検定 + baseline 永続化)、divan は最速・最小依存だが統計は記述統計4量のみで baseline 比較機能を持たない、iai は valgrind 必須・Linux系専用で事実上メンテ停止 (最終 release 2021-01)。
LunaLabs 推奨は criterion (criterion-rs / 0.8.2) の1本立て。Lang (WSL/Ubuntu・Rust 1.99)・bang-engine・将来の Rust サービスのすべてを1体系でカバーでき、CI での回帰ゲートが唯一自動化できる。iai は Windows 非対応、divan は baseline 保存がないため主軸にはしない。
クリーンルーム再実装 luna-bench-stats は現時点では不要 (r²バグ等は表示専用で意思決定に非使用・ライセンス障壁も実質なし)。将来の trigger 成立時に report 07 の提案 A を実施する。

## 詳細 (比較表)

### 1. 基本情報 (事実・一次資料)

| 項目 | criterion | divan | iai |
|---|---|---|---|
| 最新版 (crates.io) | 0.8.2 (2026-02-04 公開) | 0.1.21 (2025-04-10 公開) | 0.1.1 (2021-01-24 公開) |
| リポジトリ | bheisler/criterion.rs (参照用・開発停止) → criterion-rs/criterion.rs (2025-10-22 設立・活性) | nvzqz/divan | bheisler/iai |
| stars / open issues | 5538 / 222 (bheisler)・470 / 29 (criterion-rs) | 1455 / 51 | 654 / 33 |
| 最終 push | bheisler 2026-04-23 (実質 2025-11-29 のリダイレクト commit のみ) / criterion-rs 2026-10-02 | 2026-07-19 (docs commit・リリースは 2025-04 から停止) | 2024-08-14 (default branch の最終 commit は 2021-02-25) |
| MSRV / rust-version | 1.86 (0.8.0 で bump) | 1.80.0 (Cargo.toml 明示) | 明示なし (edition 2018)。README は「Rust 1.48 以降・直近3 stable をサポート」 |
| nightly 要件 | なし (stable) | なし (stable) | なし (stable)。`real_blackbox` feature のみ nightly (`feature(test)`) |
| ライセンス | Apache-2.0 OR MIT (デュアル) | MIT OR Apache-2.0 (デュアル) | Apache-2.0/MIT (デュアル) |
| 外部ツール依存 | gnuplot (任意・plotters へ自動フォールバック) | なし | **valgrind (cachegrind) 必須**・Windows 非対応 |
| コード規模 | src/ 48 ファイル・lib.rs 約 62KB (0.7.0 実測・report 07 より引用) | 5,056 code lines / 39 files (0.1.21・crates.io linecounts) | 317 code lines / 2 files (0.1.1・crates.io linecounts) |
| ダウンロード | 累計 3.0億 / recent 6,442万 (report 07・2026-10 時点) | 累計 9,409,033 / recent 4,073,325 | 累計 4,402,685 / recent 494,431 |

### 2. 統計の質 (比較軸1・事実)

| 観点 | criterion | divan | iai |
|---|---|---|---|
| 測定対象 | wall-clock time (ns/µs/ms)・任意のカスタム Measurement 差し替え可 | wall-clock time (FineDuration・TSC or OS timer を CLI で選択可) | **命令数・キャッシュイベント** (Cachegrind) |
| 基本統計量 | mean / median / MAD / std_dev / slope / r² | fastest / slowest / median / mean の4種のみ | Instructions / L1 Accesses / L2 Accesses / RAM Accesses / Estimated Cycles |
| 信頼区間 | **bootstrap 100,000 resamples・percentile 法 (2.5/97.5)・標準誤差あり** (report 07) | **なし** (StatsSet に CI・標準誤差フィールド自体が存在しない) | **なし** (決定論値なので CI が不要という設計) |
| 外れ値対策 | Tukey フェンスで分類・警告表示するが**統計からは除外されない** (report 07) | 4統計量に外れ値処理の記述なし (fastest/slowest が顕在化する設計) | 該当なし (1ショット実行・ばらつき自体を測定しない) |
| 変化検定 | Welch t + pooled mixed bootstrap の p 値、相対変化の CI と noise threshold (±1%) で improved/regressed/noise を自動判定 (report 07) | **変化検定なし** (同一 run 内の横並び比較のみ) | 前回 cachegrind.out.<name>.old との % diff のみ (統計検定なし) |
| 線形回帰 (slope) | Linear モードで原点通過 OLS + bootstrap | なし | なし |
| 既知バグ | **r² 計算バグ (`ss_tot` が `ss_res` を混入) が移管先 master でも未修正** (所見18)。r² は表示専用なので致命的でない | 一次資料上は既知の統計バグなし (全ファイル精査は未実施) | 既知バグなし (317 行で精査容易) |
| カスタム計測 | `Measurement` trait 差し替え・`iter_custom` (外部プロセス計測も) | `Counter` trait (ItemsCount/BytesCount/CharsCount/CyclesCount)・`AllocProfiler` (alloc カウント) | 不可 (Cachegrind 固定メトリクスのみ) |
| setup 除外 | `iter_batched` / `iter_batched_ref` | `with_inputs` でループ外に排出可 | **不可** (README の Con: "cannot exclude setup code") |

### 3. 実行速度・CI 适性 (比較軸2・事実+推測)

| 観点 | criterion | divan | iai |
|---|---|---|---|
| 1ベンチ既定所要 | warmup 3s + measurement 5s + bootstrap 100k → **1ベンチ 10〜30秒級** (report 07・構成からの推定・実測なし) | 既定 sample_count 100・反復数は自動調整。README の実例は 100 samples × 可変 iter | **1ショット×2 (calibration + bench) だが valgrind のオーバーヘッドで実時間は数十倍** (README: "considerable runtime overhead") |
| CI 短縮機能 | `--quick` (最小 100ms)・`--warm-up-time` / `--measurement-time` / `--sample-size` CLI 引数 | `--sample-count` `--sample-size` `--min-time` `--max-time` `--skip-ext-time`・`--test` (panic チェックのみ) | 短縮不可 (1ショット固定)。ただし README が CI 向きを明記 |
| CI ノイズ耐性 | wall-clock なので共有ランナー・クラウド CI でノイズを受けやすい (report 07・iai README も同指摘) | 同様 (wall-clock) | **仮想化・クラウド CI でも正確** (README: "accurate measurements even in virtualized CI environments") |
| 0.8.x の CI 向け改善 | 0.8.0 で **alloca ベースのメモリ配置ランダム化**を追加し測定ノイズ要因を低減 (CHANGELOG) | 該当なし | 該当なし |
| レポート出力 | HTML レポート + CLI 比較 (+ cargo-criterion) | コンソール tree ペインターのみ | CLI テキストのみ (Cachegrind プロファイルは callgrind_annotate 等の外部ツールで解析可) |
| Windows | 可 (plotters へ自動フォールバック) | 可 | **不可** (valgrind 非対応・README の Limitation に明記) |

### 4. 機能 (比較軸3・事実)

| 機能 | criterion | divan | iai |
|---|---|---|---|
| ベンチ grouping | `benchmark_group!` / `BenchmarkGroup` (input 範囲指定) | `#[divan::bench_group]` + `#[divan::bench]` (args / consts / generics を属性で宣言的生成) | 関数列挙のみ (`iai::main!`) |
| baseline 保存・比較 | **`--save-baseline` / `--load-baseline`・`target/criterion/<bench>/new|base` への永続化** (report 07) | **なし** (結果を filesystem に保存しない・CLI 全文に対応オプションなし) | 前回 cachegrind.out.<name>.old との % diff のみ (ファイル自体は cachegrind 出力として残る) |
| plotting | gnuplot / plotters 2バックエンド・PDF (violin/KDE 含む) + HTML レポート | コンソール tree ペインターのみ | なし |
| macro API | `criterion_group!` / `criterion_main!` | `#[divan::bench]` / `#[divan::bench_group]` | `iai::main!` / `iai::black_box` |
| 非同期ベンチ | tokio / futures / smol 対応 | なし | なし |
| スレッド計測 | なし (benches 側で実装) | `--threads A,B,C` / `Divan::threads` / `DIVAN_THREADS` でスレッド数掃引 (アトミック・ロックの競合計測) | なし |
| 並列化 | bootstrap を rayon で並列化 (`rayon` feature) | 内部スレッドプール (0.1.16 で導入・プロファイラ出力が綺麗になると CHANGELOG) | なし |
| 決定論的再現 | seed 固定オプションは扱いやすい (bootstrap 系列) | 決定論的 (反復回数の自動調整のみ・乱数なし) | **完全決定論** (キャッシュサイズ固定・ASLR 無効化) |
| test 連携 | `cargo test --benches` | **cargo-nextest 対応** (`--list --format terse`・0.1.18) と `--test` | 該当なし |

### 5. ライセンス・保守状況・既知 CVE (比較軸4・事実)

| 観点 | criterion | divan | iai |
|---|---|---|---|
| ライセンス | Apache-2.0 OR MIT (デュアル・Cargo.toml 実物確認・report 07) | MIT OR Apache-2.0 (デュアル・Cargo.toml) | Apache-2.0/MIT (デュアル・Cargo.toml) |
| release 頻度 | 0.8.0 (2025-11-29) → 0.8.1 (2025-12-07) → 0.8.2 (2026-02-04) と約2.5ヶ月間隔で活性 | 0.1.18〜0.1.21 が 2025-04 に集中。**以降リリースなし (約18ヶ月)**・repo は 2026-07 に docs commit あり | **0.1.0 / 0.1.1 (2021-01-24) 以降リリースなし (約5年8ヶ月)**・default branch HEAD は 2021-02-25 |
| ダウンロード | 累計 3.0億 / recent 6,442万 (report 07) | 累計 9,409,033 / recent 4,073,325 (2026-10-11 時点) | 累計 4,402,685 / recent 494,431 |
| 既知 CVE | **GitHub Advisory Database (rust) で `affects=criterion` 該当 0件** | **`affects=divan` 該当 0件** | **`affects=iai` 該当 0件** |
| 保守体制 | criterion-rs organization (2025-10 設立) へ移管・issues 29 で活性 | 個人メンテナ (nvzqz)・スポンサー募集あり・issues 51 | 個人メンテナ (bheisler)・README に "Experimental" 明記・互換性ポリシーは「直近3 stable」でやや陳腐化 |
| criterion 0.8.x 差分 (0.7.0 比) | 0.8.0: MSRV 1.86・async-std 廃止・alloca メモリ配置ランダム化・`Throughput::ElementsAndBytes`・NaN プロット修正 / 0.8.1: homepage 修正 / 0.8.2: alloca 非対応 target 修正・「反復時間が一様なベンチの panic」修正・dev script を公開物から除外 | 該当なし (0.1.21 が最新) | 該当なし (0.1.1 から変更なし) |

### 6. LunaLabs 対象別適性 (提案)

| 対象 | 推奨 | 理由 |
|---|---|---|
| Lang (WSL/Ubuntu・Rust 1.99) | **criterion (0.8.x)** | Lang を Rust ライブラリ/バイナリとして計測する場合、group + baseline + improved/regressed 自動判定がそのまま使える。iai は Linux 専用で Lang 側が Windows でも動くなら適用外。divan は baseline 保存がなく Lang の E2E 回帰検出に使えない |
| bang-engine | **criterion 主軸**・iai は補助 (Linux のみ) | 命令数の決定論比較は iai が原理的に強いが、valgrind 前提が CI に乗らない制約が残る (推測: bang-engine の CI 環境は未確認) |
| 将来の Rust サービス | **criterion** | デファクト・HTML レポート・CI 親和性。ただし HTML はエスケープ未対策 (report 07) なので共有範囲は要制御 |

### 推奨 (提案): criterion (criterion-rs / 0.8.2) を主軸に1本立て

理由:
1. 3候補で唯一 baseline 永続化 + 統計的変化検定 + 回帰判定 (improved / regressed / noise) を自動化できる (report 07・analysis/compare.rs)
2. デファクト (累計 3億 DL)・book ドキュメントが充実・criterion-rs 移管後も 0.8.x が約2.5ヶ月間隔でリリースされている
3. 全プラットフォーム (Windows 含む) で動作し、LunaLabs の Win11 開発機 + WSL/Ubuntu + 将来の Linux サービスを1体系でカバーできる
4. 0.8.0 の alloca によるメモリ配置ランダム化は CI ノイズ低減に効く (CHANGELOG 明記)

非推奨の理由:
- **divan を主軸にしない**: baseline 保存・比較機能が存在しない (CLI 全文確認・`--save-baseline` 相当なし) ため CI の回帰ゲートが作れない。release が約18ヶ月停滞しており保守リスクが中程度。位置づけは「軽量スポット計測・属性マクロの記述性 (args/consts/generics)・nextest 連携が欲しい场合の optional」
- **iai を主軸にしない**: valgrind 必須・Windows 非対応・setup 除外不可・syscall/IO 非計測 (README の Con/Limitation)・統計検定なし。さらに**保守が約5年8ヶ月停止**。LunaLabs 全対象 (Windows 含む) を1体系でカバーできない
- ただし iai は README 自身が "complement to Criterion-rs, not a competitor" と明記しており、決定論的命令数比較は criterion と**相補**。将来 Linux 限定のマイクロ回帰ゲートが欲しくなったら **追加導入は十分に妥当** (optional・保守停止リスクを承知で)

### クリーンルーム再実装 `luna-bench-stats` の要否 (提案)

**結論: 現時点では作らない (不要)。**
理由:
- report 07 で発見された r² バグ・Tukey 非除外はいずれも**表示専用パス**で意思決定には使われていない (R² は CLI verbose と HTML 表示のみ・grep 済み)。点推定 (median/mean) と CI は bootstrap で妥当
- criterion は Apache-2.0/MIT デュアルで、内部ツール利用のライセンス障壁は実質ない
- 同等機能 (bootstrap 100k + 回帰検定 + baseline 永続化 + HTML) の再実装工数は report 07 の見積で数日超。効果に対して過大

**将来に再実装が必要になる trigger**: (a) criterion を dev-dependency としてすら持ちたくない成果物 (Lang 自体の配布物) ができた場合、(b) 上流 r² バグ等を放置できない品質要件が付いた場合、(c) bootstrap の seed 固定による決定論的再現を CI で要求された場合。いずれかが成立した時点で report 07 の提案 A (`luna-bench-stats`) を実施する。現時点では criterion 依存を dev-dependencies に閉じるのが最適。

## 出典 (URL)

一次資料のみ参照 (ダウンロード/raw 取得のみ・clone は未実行・git コマンドは一切使用していない)。

Divan:
1. https://raw.githubusercontent.com/nvzqz/divan/main/README.md — 位置づけ "Comfy benchmarking"・Rust 1.80.0 要件・出力フォーマット (fastest/slowest/median/mean/samples/iters)・`--test` による CI チェック・デュアルライセンス表記
2. https://raw.githubusercontent.com/nvzqz/divan/main/Cargo.toml — version 0.1.21・rust-version 1.80.0・license "MIT OR Apache-2.0"・依存 (divan-macros/cfg-if/clap 4/condtype/regex-lite・unix は libc)・features (wrap_help/dyn_thread_local)
3. https://raw.githubusercontent.com/nvzqz/divan/main/src/stats/mod.rs — **StatsSet が fastest/slowest/median/mean の4フィールドのみ** (CI・標準誤差・p 値・外れ値処理の定義が存在しないことの直接証拠)
4. https://raw.githubusercontent.com/nvzqz/divan/main/src/stats/sample.rs — SampleCollection (sorted_samples・iter_count・total_duration)
5. https://raw.githubusercontent.com/nvzqz/divan/main/src/cli.rs — CLI 全文。`--save-baseline` 相当が存在しないこと・`--threads` `--sample-count` `--sample-size` `--min-time` `--max-time` `--skip-ext-time` `--timer os|tsc` `--test` の存在・nextest 判別
6. https://raw.githubusercontent.com/nvzqz/divan/main/CHANGELOG.md — 0.1.21 (2025-04-09) が最終リリース・Unreleased に Unit→NoInput 改称・スレッドプール per-run 化
7. https://api.github.com/repos/nvzqz/divan — stars 1455 / open_issues 51 / pushed_at 2026-07-19 / archived false
8. https://api.github.com/repos/nvzqz/divan/commits?per_page=5 — 最終 commit "Document ways to run the Test action" (2026-07-19)
9. https://crates.io/api/v1/crates/divan — 0.1.21 (2025-04-10)・5,056 code lines/39 files・累計 9,409,033・recent 4,073,325・license "MIT OR Apache-2.0"

Iai:
10. https://raw.githubusercontent.com/bheisler/iai/main/README.md — valgrind 必須・Windows 非対応 (Limitation)・criterion との比較表 (Pro/Con/Mixed/Limitation)・"complement not competitor"・Experimental・Rust 1.48+/直近3 stable・Cachegrind 出力例 (Instructions/L1/L2/RAM/Estimated Cycles)
11. https://raw.githubusercontent.com/bheisler/iai/main/Cargo.toml — version 0.1.1・edition 2018・license "Apache-2.0/MIT"・features (macro / real_blackbox)・`[[bench]] harness = false`
12. https://raw.githubusercontent.com/bheisler/iai/main/src/lib.rs — cachegrind 起動 (`valgrind --tool=cachegrind --I1=32768,8,64 --D1=32768,8,64 --LL=8388608,16,64`)・calibration (`--iai-run -1`) を saturating_sub で差し引き・Estimated Cycles = l1 + 5*l3 + 35*ram (Itamar Turner-Trauring 式)・percentage_diff・`setarch <arch> -R` で ASLR 無効化・`IAI_ALLOW_ASLR`・cachegrind.out.<name>.old との比較
13. https://raw.githubusercontent.com/bheisler/iai/main/CHANGELOG.md — [0.1.1] "Initial implementation." のみ
14. https://api.github.com/repos/bheisler/iai — stars 654 / open_issues 33 / pushed_at 2024-08-14 / archived false
15. https://api.github.com/repos/bheisler/iai/commits?per_page=5 — default branch (main) HEAD は 2021-02-25 "Add an environment variable - IAI_ALLOW_ASLR"
16. https://crates.io/api/v1/crates/iai — 0.1.1 (2021-01-24)・317 code lines/2 files・累計 4,402,685・recent 494,431・num_versions 2

Criterion (report 07 との重複を避け、0.8.x 差分と移管の確認に限定):
17. https://raw.githubusercontent.com/criterion-rs/criterion.rs/master/CHANGELOG.md — 0.8.0 (2025-11-29): BREAKING async-std 廃止・MSRV 1.86/stable 1.91.1・alloca ベースのメモリ配置ランダム化・`Throughput::ElementsAndBytes`・summary page の throughput プロット・NaN プロット修正 / 0.8.1 (2025-12-07): homepage 修正 / 0.8.2 (2026-02-04): alloca 非対応 target 修正・一様反復時間の panic 修正・dev script の公開物除外
18. https://raw.githubusercontent.com/criterion-rs/criterion.rs/master/src/stats/bivariate/regression.rs — **r_squared の `ss_tot = ss_res + (y - y_bar).powi(2)` バグが移管先 master でも未修正** (report 07 の bheisler master 所見を移管先へ拡張確認した新規事実)
19. https://api.github.com/repos/criterion-rs/criterion.rs — stars 470 / open_issues 29 / pushed_at 2026-10-02 / created 2025-10-22 / default_branch master
20. https://crates.io/api/v1/crates/criterion — default_version 0.8.2 (report 07 より引用)

CVE 照会 (該当なしの直接証拠・対照実験で対照性を確認):
21. https://api.github.com/advisories?ecosystem=rust&per_page=100&affects=criterion — `[]`
22. https://api.github.com/advisories?ecosystem=rust&per_page=100&affects=divan — `[]`
23. https://api.github.com/advisories?ecosystem=rust&per_page=100&affects=iai — `[]`
24. https://api.github.com/advisories?ecosystem=rust&severity=critical&per_page=2 — 非空配列を返すことを確認 (21-23 の `[]` が「フィルタ未適用で空」ではないことの対照)

内部資料 (読み参照):
25. projects/software/oss4/reports/07-criterion-analysis.md — criterion 0.7.0 の統計解明。本レポートは重複を避け、divan・iai との比較観点のみ展開

## 確信度 (high/medium/low) と未検証事項

**high (一次資料で直接確認)**

- 3 crate の最新バージョン・公開日・ライセンス・MSRV (crates.io API + Cargo.toml + README)
- divan の統計が fastest/slowest/median/mean の4量のみで、CI・標準誤差・外れ値処理を持たないこと (src/stats/mod.rs の StatsSet 定義)
- divan に baseline 保存・比較機能が存在しないこと (src/cli.rs の CLI 全文)
- iai が valgrind cachegrind を外部プロセスとして叩き、calibration 差し引きと % diff のみを行うこと (src/lib.rs)
- iai の Windows 非対応・setup 除外不可・syscall/IO 非計測 (README の Limitation)
- 3 crate とも GitHub Advisory Database に該当 advisory がないこと (affects フィルタ・対照実験済み)
- criterion-rs への移管と 0.8.x の release 間隔・差分内容 (CHANGELOG + repos API)
- report 07 で確認済みの criterion 統計 (bootstrap CI・Tukey 非除外・r² バグ)

**medium (信頼できるが範囲が限定的)**

- 「divan の release 停滞 = 保守リスク」の評価 (repo は 2026-07 に commit があるが docs 修正のみと解釈)
- criterion の 1 ベンチ 10〜30秒級は report 07 の構成からの推定 (本レポートで実測していない)
- iai の valgrind オーバーヘッド倍数 (README に "considerable" とのみ)
- LunaLabs 対象別適性の評価 (Lang/bang-engine の実際の計測方法は未確認・推測を含む提案)

**low (未確認・推測に近い)**

- divan の actual 実行速度 (計測未実施)
- RustSec (rustsec.org) DB との直接照合 (GitHub Advisory DB のみ)
- divan の未精査バグ有無 (src/stats は小さいが全ファイル精査は未実施)
- WSL Ubuntu-24.04 (Rust 1.99) での iai 実動作 (valgrind のインストール・cachegrind 動作)

**未検証事項 (明示)**

1. 実測ベンチマーク (ビルド・実行未実施・静的解析 + 公式ドキュメントのみ)
2. RustSec DB との直接照合
3. divan の長期保守見通し (個人メンテナ・スポンサー依存)
4. WSL Ubuntu での iai 実動作
5. criterion 0.8.2 の lib.rs 行数・全依存関係の再確認 (report 07 は 0.7.0 ベース)
6. Lang/bang-engine が Rust から計測可能な粒度 (E2E 計測の実現性)
7. bang-engine / Lang の CI 環境が valgrind を導入可能か

## 次アクション

1. **(即・Supervisor 確認) 採用決定**: criterion (criterion-rs 0.8.2) を主軸に採用し、divan は optional (軽量スポット計測)・iai は将来の Linux 限定マイクロ回帰ゲートでのみ検討、という2段構えで合意を取る
2. **(即) 依存追加の準備**: `projects/software/*/Cargo.toml` の dev-dependencies に `criterion = "0.8"` + `[[bench]] harness = false` を追加するかを決定 (Lang 側への計測フック設計と併せて report 07 と相同の確認)
3. **(短期・実測)**: WSL Ubuntu で criterion 0.8.2 を1ベンチだけ回し、所要時間 (既定 vs `--quick`) と Linear/Flat の実効サンプリングを確認。report 07 の B1-B7 受け入れ条件に反映
4. **(短期) CI 設定**: warm-up-time / measurement-time / sample-size の CI 向け縮小値と `--save-baseline` の運用 (artifact 保存) を決める。既定 10〜30秒/ベンチは CI 予算に応じて 5 秒以下へ
5. **(中期) HTML レポートの共有範囲決定**: report 07 で指摘の HTML エスケープ未対策に対し、レポート共有の可否・脅威モデルを決める
6. **(任意・将来) iai の WSL 実証**: Linux 限定の決定論的回帰ゲートが必要になったら、valgrind 導入 + Lang VM ベンチ1本で iai を試す (保守停止リスクを承知で)
7. **(条件付き) luna-bench-stats の再実装**: trigger (a)(b)(c) のいずれかが成立した時のみ、report 07 の提案 A を実施

以上
