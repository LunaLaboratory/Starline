# 07-criterion-analysis

- カテゴリ: A
- 対象: criterion@0.7.0 / https://github.com/bheisler/criterion.rs (commit `3dbc6c618acb48885066422d81d50729aa17b2b7`, master, shallow clone)
- 実施日: 2026/10/10
- 実行者: subagent-A-oss07 (Supervisor [kagerou] 配下・カテゴリ A・再投入)

## 要約 (3行以内)

criterion 0.7.0 (crates.io 上の bheisler 版最終リリース、2025-07-25) を一次資料レベルで解析した。統計の中核は「ブートストラップ分布のパーセンタイル法」で、nresamples=100,000・信頼水準 0.95 が既定、平均/中央値/MAD/標準偏差/slope を同時推定する。
外れ値は Tukey 法で「分類・表示のみ」で統計からは除外されない、R² は表示専用、という実態を行レベルで確認した。
**重大な実装バグを 1 件発見**: `r_squared` の `ss_tot` 累積式が `ss_res` を混入しており、報告される R² が系統的に過小評価される (regression.rs:48)。master (HEAD) でも未修正。

## 詳細

### 1. crate 構成 (事実)

出典: `Cargo.toml` (ルート)、`src/` ディレクトリ一覧、`.github/workflows/`

- workspace: メンバー `.` と `plot` の 2  crate。`plot` は `criterion-plot` (パブリックな描画プリミティブ、プロキシで gnuplot にコマンドを送る方式) [Cargo.toml L5-7, L30]
- パッケージ情報: `name = "criterion"`, `version = "0.7.0"`, `edition = "2021"`, `rust-version = "1.80"`, `license = "Apache-2.0 OR MIT"`, `repository = "https://github.com/bheisler/criterion.rs"` [Cargo.toml L20-33]
- 主要依存 (必須): `anes` (ANSI 制御), `criterion-plot`, `itertools`, `serde`, `serde_json`, `ciborium`, `clap 4.5` (default-features 無効・`std`/`help` のみ), `walkdir`, `tinytemplate 1.1` (HTML テンプレート), `cast`, `num-traits`, `oorandom 11.1` (ブートストラップ用 RNG), `regex` (default-features 無効) [Cargo.toml L38-53]
- 任意依存: `rayon` (ブートストラップ並列化)、`csv` (csv_output)、`futures`/`smol`/`tokio` (async 実行) [Cargo.toml L56-74]
- 既定 feature: `default = ["rayon", "plotters", "cargo_bench_support"]` (crates.io API より)。`plotters` feature で `plotters_backend` が有効化される (ソース内 `#[cfg(feature = "plotters")]`) [src/plot/mod.rs L2-3]
- ソースは `src/` に 48 ファイル、約 62 KB の `lib.rs` を中心に、`analysis/`, `stats/`, `plot/`, `html/` が主要モジュール。

主要モジュールの役割 (ファイルパス・行数は実測):

| モジュール | ファイル | 規模 | 役割 |
|---|---|---|---|
| エントリ/設定/CLI | `src/lib.rs` | 62,166 B | `Criterion` 構造体、既定 config、`SamplingMode`、clap による CLI 引数、`black_box` |
| ベンチハーネス駆動 | `src/routine.rs` | 9,652 B | `Routine` trait: `warm_up` / `sample` / `test` / `profile` |
| 計測ループ | `src/bencher.rs` | 26,820 B | `Bencher::iter` / `iter_custom` / `iter_batched(_ref)`、同期+async 2 系統 |
| 解析ドライバ | `src/analysis/mod.rs` | 11,753 B | 共通解析フロー (warmup→sample→統計→回帰→比較→レポート) |
| 比較 | `src/analysis/compare.rs` | 4,560 B | t 検定 + 相対変化のブートストラップ |
| 統計 (1 変量) | `src/stats/univariate/*` | 計 8 ファイル | `sample.rs` / `percentiles.rs` / `resamples.rs` / `bootstrap.rs` / `mixed.rs` / `outliers/tukey.rs` / `kde/*` |
| 統計 (2 変量) | `src/stats/bivariate/*` | 4 ファイル | `regression.rs` (slope・r²) / `bootstrap.rs` / `resamples.rs` / `mod.rs` |
| 統計コア | `src/stats/mod.rs` | 2,709 B | `Distribution` (CI・p 値) / `dot` / `sum` / `Tails` |
| 推定値の入れ物 | `src/estimate.rs` | 5,511 B | `Estimate` / `ConfidenceInterval` / `Estimates` / `Distributions` / `build_estimates` |
| CLI レポート | `src/report.rs` | 28,903 B | `CliReport`、`BenchmarkId`、`make_filename_safe`、変化判定 |
| HTML レポート | `src/html/mod.rs` + `.tt` | 28,537 B + 4 テンプレート | tinytemplate による HTML 生成 |
| CSV レポート | `src/csv_report.rs` | 3,050 B | `csv` feature 時のみ |
| プロット | `src/plot/**` (+ `plot/src/**`) | 計 19 ファイル | `Plotter` trait と gnuplot / plotters の 2 バックエンド |
| cargo-criterion 連携 | `src/connection.rs` | 12,421 B | localhost TCP (環境変数 `CARGO_CRITERION_PORT`) |
| 設定 | `src/benchmark.rs`, `src/benchmark_group.rs` | 2,128 B + 19,187 B | `BenchmarkConfig` / 部分設定のマージ |
| ファイル I/O | `src/fs.rs` | 2,628 B | `load`/`save`/`mkdirp`/`cp`/`list_existing_benchmarks` |
| プロファイラ | `src/profiler.rs` | 1,512 B | 外部プロファイラ起動 |

テスト: `tests/criterion_tests.rs` 1 件、`benches/` に 12 件 (async、カスタム計測、外部プロセス、特殊文字名、サンプリングモード等)。CI は `ci.yaml` と `audit.yml` (cargo-audit) [.github/workflows/]

### 2. ベンチマーク実行モデル (事実・行レベル)

全体フローは `analysis::common` [src/analysis/mod.rs L39-259]。4 フェーズ構成は book にも明記 [book/src/analysis.md L5-10]。

#### 2.1 warmup

- `Routine::warm_up` (同期系) [src/routine.rs L258-283]: `b.iters` を 1 → 2 → 4 → … と倍増させながら routine を呼び、累積 `elapsed_time` が `warm_up_time` を超えたら `(elapsed_ns, total_iters)` を返す。
- 既定 `warm_up_time = 3s` [src/lib.rs L414]
- 得られた `met` (mean execution time) = `wu_elapsed / wu_iters` [src/routine.rs L159] が以後の反復回数見積もりに使われる。

#### 2.2 sample size / iteration count 制御

- `n = config.sample_size` (既定 **100**) [src/routine.rs L161, src/lib.rs L412]
- `m_ns = config.measurement_time.as_nanos()` (既定 **5s**) [src/routine.rs L134, src/lib.rs L409]
- サンプリングモード決定 `SamplingMode::choose_sampling_mode` [src/lib.rs L1352-1375]:
  - `Linear` → そのまま Linear / `Flat` → そのまま Flat / `Auto` (既定):
    - `total_runs = n(n+1)/2`
    - `d = ceil(target_time / met / total_runs)`
    - `expected_ns = total_runs * d * met`
    - `expected_ns > 2 * target_time` なら **Flat**、そうでなければ **Linear**
- `ActualSamplingMode::iteration_counts` [src/lib.rs L1386-1448]:
  - **Linear**: `total_runs = n(n+1)/2`, `d = ceil(m_ns / met / total_runs)` (下限 1)、反復回数列は `[d, 2d, 3d, …, nd]`。`d == 1` (時間内に収まらない) 場合は警告と推奨 sample size を表示
  - **Flat**: `time_per_sample = m_ns / n`, `iterations_per_sample = max(ceil(time_per_sample / met), 1)`、全サンプル同数
- **線形回帰による外挿で slope を「typical」推定値として採用**するのは Linear モードのときだけ [src/analysis/mod.rs L152-157, src/estimate.rs L115-117]。Flat モードでは slope は `None`。
- 時間超過時の推奨値算出: `recommend_linear_sample_size` [src/lib.rs L1454-] は `n(n+1) = 2*target/met` を二次方程式で解く (実装は経験的に `c = target/met` を使用)。

#### 2.3 計測

- `Bencher::iter` [src/bencher.rs L83-95]: `for _ in 0..self.iters { black_box(routine()) }`、`Instant::now()` と `measurement.start()/end()` で計測。`measurement.start()`/`end()` は別システム (外部プロセスの場合はその中で計測) [src/measurement.rs]。
- `iter_custom` [src/bencher.rs L131-140]: routine 側が自分で計測値を返す方式 (複数スレッド協調など)。
- `iter_batched` / `iter_batched_ref` [src/bencher.rs L234-277, L322-364]: setup を計測区間の外に出す。`BatchSize::PerIteration` (1 反復ごと) / `SmallInput` / `LargeInput` / `NumBatches(n)` でバッチ幅を制御 [src/bencher.rs L160-175 の doc]。
- 1 サンプル = 1 回の `bench()` 呼び出しで、**個別反復は計測せずサンプル全体を計測**する [book/src/analysis.md L30]。
- `avg_times[i] = times[i] / iters[i]` [src/analysis/mod.rs L124-129]。`Sample::new` は **NaN 禁止・要素数 2 以上**を assert [src/stats/univariate/sample.rs L31]
- `times` に 0.0 が含まれる場合はエラーを出して解析中断 [src/analysis/mod.rs L114-122]

#### 2.4 quick モード (`--quick`)

`Routine::sample` の先頭 [src/routine.rs L92-132]: `n` を 1→2→4 と倍増させ、`stdev < significance_level * t` かつ経過時間 > 100ms で打ち切り。目標 5s・最小 100ms。係数は経験式 (`t = (t_prev + 2*t_now)/5`, `stdev = sqrt((t_prev-t)² + (t_now-2t)²)`)。

#### 2.5 永続化 / baseline

`target/criterion/<ベンチ名>/` 配下に `new/`, `base/`, `change/` を生成 [src/fs.rs, src/analysis/mod.rs L131-181, L339-370]。`sample.json` (iters/times/sampling_mode), `estimates.json`, `tukey.json` (フェンス), `benchmark.json` (BenchmarkId), `raw.csv` (csv feature 時)。`--save-baseline` で `new/` → `base/` にコピー、`--load-baseline` で過去サンプルを読み込んで再計測をスキップ [src/analysis/mod.rs L64-81]。

### 3. 統計計算の精確定義 (リバースエンジニアリング・行レベル)

以下はすべて実装ファイルの該当行を直接読んで数式化したもの。引用は出典明記の短い抜粋のみ。

#### 3.1 平均・中央値・MAD・標準偏差

| 統計量 | 定義 (実装準拠) | 出典 |
|---|---|---|
| 平均 `mean` | `Σx_i / n` | sample.rs L52-56 |
| 分散 `var` | `Σ(x_i - mean)² / (n-1)` (**不偏分散**、二段階計算) | sample.rs L187-199 |
| 標準偏差 `std_dev` | `sqrt(var)` | sample.rs L146-148 |
| 中央値 `median` | `at(50)` (下記percentile 補間) | percentiles.rs L64-66 |
| MAD | `1.4826 × median(|x_i - median|)` | sample.rs L64-77 |
| MAD% | `mad / median × 100` | sample.rs L83-92 |
| SD% | `std_dev / mean × 100` | sample.rs L153-159 |

- 平均・分散・和は `fold(A::cast(0), Add::add)` の素直な累積 (**Kahan 補正なし**) [src/stats/mod.rs L105-112, sample.rs L193-196]。fn f32 の場合は丸め誤差が無視できない可能性 (推測)。
- `sum` と `dot` は `crate::stats::{sum, dot}` [src/stats/mod.rs L96-112]。

#### 3.2 percentile (線形補間)

`Percentiles::at_unchecked` [src/stats/univariate/percentiles.rs L20-38]。ソート済み配列 `v` (長さ `L`) に対し:

```
len = L - 1
if p == 100: return v[len]
rank = (p / 100) * len
integer = floor(rank); fraction = rank - integer
return v[integer] + (v[integer+1] - v[integer]) * fraction
```

- いわゆる "type 7" (Excel の `PERCENTILE.INC` と同型) の線形補間。p=100 のときのみ `v[len]`。
- ソートは `sort_unstable_by` (rayon feature 時は `par_sort_unstable_by`) [sample.rs L131-135]。NaN は `partial_cmp` が `None` を返したら `Ordering::Equal` とするフォールバック (発生しない前提) [sample.rs L120-129]。

#### 3.3 異常値検出 — 実際に使うのは Tukey 法 (分類のみ)

`tukey::classify` [src/stats/univariate/outliers/tukey.rs L253-275]:

```
(q1, _, q3) = percentiles().quartiles()
iqr = q3 - q1
fences = (q1 - 3*iqr, q1 - 1.5*iqr, q3 + 1.5*iqr, q3 + 3*iqr)
          (severe-low) (mild-low)     (mild-high)  (severe-high)
```

ラベルは `LowSevere / LowMild / NotAnOutlier / HighMild / HighSevere` の 5 値 [tukey.rs L210-221]。

**重要 (事実)**: 分類結果は**統計計算からは除外されない**。
- book に明記: "Note, however, that outlier samples are _not_ dropped from the data, and are used in the following analysis steps along with all other samples." [book/src/analysis.md L42]
- `analysis::common` では `tukey::classify(avg_times)` の結果を `MeasurementData.avg_times` としてレポート/プロットに渡すだけ [src/analysis/mod.rs L141, L224-231]。統計推定に渡す `avg_times` は分類前の生サンプル [src/analysis/mod.rs L151]。
- 外れ値は CLI に「Found N outliers among M measurements (x%)」と警告表示されるのみ [src/report.rs L453-484]。PDF プロットでも外れ値のマーカー表示に使われる [src/plot/gnuplot_backend/pdf.rs L95, L107; src/plot/plotters_backend/pdf.rs L294]。

#### 3.4 信頼区間 — ブートストラップ + パーセンタイル法

- リサンプル生成 `Resamples::next` [src/stats/univariate/resamples.rs L31-59]: 母サンプルから **同サイズ n を復元抽出 (with replacement)**、index は `oorandom` の一様乱数。1 リサンプルにつき n 回抽定。
- 既定 `nresamples = 100_000` [src/lib.rs L411]。1000 未満に下げると警告 [src/lib.rs L562-565, src/benchmark_group.rs L147-149]。
- 1 変量ブートストラップ `Sample::bootstrap` [src/stats/univariate/sample.rs L207-249]: rayon feature 時は `into_par_iter().map_init(...)` で **スレッドごとに `Resamples` を 1 つ生成**してから連続使用。
- **信頼区間** `Distribution::confidence_interval` [src/stats/mod.rs L42-59]:

```
assert 0 < cl < 1
lb = percentiles.at(50 * (1 - cl))    // cl=0.95 → 2.5 percentile
ub = percentiles.at(50 * (1 + cl))    // cl=0.95 → 97.5 percentile
```

- **標準誤差** `standard_error` = ブートストラップ分布自体の標準偏差 [src/estimate.rs L61, L89]。
- 信頼水準既定 `confidence_level = 0.95` [src/lib.rs L408]。
- 信頼区間は **基本 (percentile) ブートストラップ法**。BCa でも Studentized でもない (事実)。
- `FIXME(privacy)` コメント: `at_unchecked()` を使うべき、という自己言及 [src/stats/mod.rs L54]。

#### 3.5 変化検出 (comparison)

`analysis::compare::common` [src/analysis/compare.rs L16-69] → `t_test` + `estimates`:

- **Welch の t 統計量** `Sample::t` [src/stats/univariate/sample.rs L171-180]:

```
t = (x_bar - y_bar) / sqrt(s2_x/n_x + s2_y/n_y)      // s2 は不偏分散
```

- t 分布は **mixed ブートストラップ** [src/stats/univariate/mixed.rs L11-43]: 2 サンプルをプールして `n_a + n_b` サイズで復元抽出し、先頭 `n_a` を a・残りを b とする (帰無仮説「同じ分布」の下での再抽出)。`t_distribution` の非有限値は除外する HACK あり [src/analysis/compare.rs L86-95] (コメントに "sample size is very small" 時の対処と明記)。
- **p 値** `Distribution::p_value` [src/stats/mod.rs L63-75]:

```
hits = |{x in distribution : x < t}|
p = min(hits, n - hits) / n * tails        // tails: Two → 2, One → 1
```

- 相対変化の点推定 [src/analysis/compare.rs L108-113]: `mean: a.mean()/b.mean() - 1`, `median: a.median()/b.median() - 1`。二変量ブートストラップは `univariate::bootstrap` [src/stats/univariate/mod.rs L29-101] で、**a のリサンプルは chunk ごとに 1 回、b は反復ごとに再抽出**する (a 固定・b 変動で分布を作る特殊な方式) [src/stats/univariate/mod.rs L51-63]。
- 判定 [src/report.rs L600-634, L783-795]:
  - `different_mean = p_value < significance_level` (既定 0.05)
  - `different_mean == false` → "No change in performance detected."
  - `true` のとき相対変化の CI と `noise_threshold` (既定 0.01 = ±1%) を比較:
    - `lb < -noise && ub < -noise` → **improved**
    - `lb > noise && ub > noise` → **regressed**
    - それ以外 → "Change within noise threshold." (非有意)

#### 3.6 線形回帰 (slope) と r²

`Slope` [src/stats/bivariate/regression.rs]:

- `Slope::fit` [regression.rs L20-28] — **原点を通る**直線 `y = m*x` の OLS:

```
m = Σ(x_i * y_i) / Σ(x_i * x_i)        // dot(x,y) / dot(x,x)
```

- 傾き分布は `Data::bootstrap(nresamples, |d| Slope::fit(d).0)` [src/analysis/mod.rs L275-279] で取得。slope の推定値・CI・SE もブートストラップ分布から [src/analysis/mod.rs L281-296]。
- `r_squared` [regression.rs L33-52] — **決定係数。ただし実装にバグあり**:

```
y_bar = Σy / n
ss_res = Σ(y_i - m*x_i)²                     // 正しい
for (&x, &y) in data.iter() {
    ss_res = ss_res + (y - m * x).powi(2);    // 正しく累積
    ss_tot = ss_res + (y - y_bar).powi(2);    // ← BUG: ss_tot ではなく ss_res を参照
}
r² = 1 - ss_res / ss_tot
```

影響 (推測・数値実験で確認): `ss_tot` の最終値は `ss_res_final + (y_last - y_bar)²` となり、正しい `Σ(y-y_bar)²` ではない。よって報告 R² は `r²_true ≤ r²_reported` の方向に崩れる。実測例: `x=[1,2,3,4]`, `y=[1.1,1.9,3.2,3.8]` で slope=0.99、正しい r²=0.978444 に対し報告値は 0.945719。また完全フィット (`ss_res=0`) かつ `y_last == y_bar` の場合は `ss_tot = 0` となり除算 → NaN/inf になり得る (未実測・推測)。
- **R² の使われ方**: 表示のみ。CLI verbose 出力 [src/report.rs L706-715] と HTML レポート [src/html/mod.rs L373-381] から呼ばれるだけで、閾値判定・サンプル数自動調整には使われていない (grep で `r_squared` の呼び出しは report.rs と html/mod.rs のみ)。
- したがって**「slope の r² を使った sample size 自動調整」は 0.7.0 には存在しない** (指示書にあった前提との差異)。存在するのは「measurement_time に収まる反復回数 d の自動算出」[src/lib.rs L1393-1419] と「Auto → Linear/Flat の自動選択」[src/lib.rs L1361-1372] と「d==1 落下ち時の推奨 sample size 提示」[src/lib.rs L1402-1417, L1431-1443] のみ。

#### 3.7 KDE (補助)

- カーネル: Gaussian [src/stats/univariate/kde/kernel.rs]
- バンド幅: Silverman 則 `h = σ * (4/(3n))^(1/5)` [src/stats/univariate/kde/mod.rs L79-90]
- 密度推定 `f(x) = (1/(h*n)) * Σ K((x - x_i)/h)` [kde/mod.rs L58-69]
- 用途は PDF プロット (violin/PDF) のみで、推定値の計算には使われない。

### 4. 評価

#### 4.1 LICENSE (実物確認済み・事実)

- リポジトリ直下に **2 ファイル実在**: `LICENSE-APACHE` (11,048 B) と `LICENSE-MIT` (1,083 B) [ディレクトリ一覧]
- `LICENSE-MIT` 実物: `Copyright (c) 2014 Jorge Aparicio` + MIT 本文 [LICENSE-MIT L1-25]
- `Cargo.toml` に **デュアルライセンス明記**: `license = "Apache-2.0 OR MIT"` [Cargo.toml L28]
- crates.io API でも `"license":"Apache-2.0 OR MIT"` を確認 (v0.7.0 / v0.8.2 とも) [https://crates.io/api/v1/crates/criterion]
- GitHub メタデータの `license.key` は `apache-2.0` のみ (GitHub は OR 式の先頭を拾うためで、実態はデュアル)
- **結論 (事実)**: デュアルライセンス (Apache-2.0 または MIT を選択可能)。LunaLabs 内部ツール・再実装のどちらでも制約は実質ない。MIT 側は copyright 表示が要求されるため、派生物には `Copyright (c) 2014 Jorge Aparicio` の保持が必要 (義務)。
- 注意: Apache-2.0 を選ぶ場合は NOTICE 相当の扱いと特許条項の確認が必要 (提案)。`LICENSE-APACHE` の完全な条文精査は今回未実施 (時間箱のため)。

#### 4.2 保守状況 (事実 + 判断)

- **リポジジトリ移管が進行中**: README に "Due to Brook being missing for extended periods of time, active development of Criterion has moved to a new [Criterion-rs] organization. Please direct your new PRs and issues to the new [criterion.rs repo]" [README.md L5-7]
- bheisler/criterion.rs の HEAD = `3dbc6c618acb48885066422d81d50729aa17b2b7` (2025-11-29, Berkus Decker, "Redirect new contributions to Criterion-rs organization (#899)")。**この commit 以降実質的な開発コミットはない** (README リダイレクトのみ) [GitHub commits API]
- `pushed_at: 2026-04-23`、open issues **222**、stars 5538、archived ではない [GitHub repos API]
- **GitHub Releases は 0 件** (releases API が空配列)。リリースは crates.io 経由のみ。
- 移管先 `criterion-rs/criterion.rs`: 作成 2025-10-22、`pushed_at: 2026-10-02`、open issues 29、stars 469。**活発にメンテされている**。
- crates.io では `criterion` の最新は **0.8.2** (2026-02-04 公開、repository は criterion-rs/criterion.rs)。**0.7.0 は bheisler 組織から出た最後のリリース** (2025-07-25) [crates.io API]
- ダウンロード数: 累計 3.0 億、recent 6,442 万 (2026-10 時点) — 事実上の業界標準 (デファクト)
- 結論 (判断): **0.7.0 は解析対象として妥当だが、利用・追従は 0.8.x / criterion-rs を基準にすべき**。CVE/RustSec advisory の有無は今回未確認 (未検証事項)。

#### 4.3 LunaLabs 用途適性 (提案)

対象: Lang コンパイラ・Rust ライブラリの性能比較。`projects/software/*/Cargo.toml` に criterion / iai / divan の記述は現状 **ゼロ** (grep 確認済み)。よって新規導入の判断になる。

| 観点 | 評価 |
|---|---|
| Rust ライブラリの性能比較 | **最も適する** (デファクト、CI 親和性、HTML レポート、baseline 比較が強力) |
| Lang コンパイラの性能比較 | △〜○。Lang 側を Rust から叩けるなら benchmark group + `--save-baseline` で回帰検出まで使える。Lang 処理系の起動オーバーヘッドが大きい場合、反復回数 `d` が極端に大きくなり Linear モードが破綻しやすい (`d==1` 警告パス) [src/lib.rs L1402-1417] |
| CI での実行時間 | ✕ 注意。既定 warmup 3s + measurement 5s + bootstrap 100k resamples で、**1 ベンチあたり 10〜30 秒級** (実測ではなく構成からの推定)。`--quick` (最小 100ms) または `measurement_time`/`sample_size`/`nresamples` の縮小がほぼ必須 (提案) |
| 決定論性の要求 (iai 的な比較) | ✕。criterion は wall-clock 中心で統計ノイズを確率的に扱う設計。命令数・サイクル数の決定論的比較には向かない |
| 依存の重さ | △。clap/regex/walkdir/ciborium/tinytemplate/criterion-plot + 任意で rayon/csv。Lang 側のテストバイナリに持ち込みたくない場合は `--no-default-features` や別クレート分離を検討 (提案) |

#### 4.4 統合工数 (提案・見積)

- Rust ライブラリへの導入: `Cargo.toml` に `[dev-dependencies] criterion = "0.7"` + `[[bench]]` エントリ、`benches/*.rs` を `criterion_group!`/`criterion_main!` で記述。**半日〜1日** (テストは既存 `tests/criterion_tests.rs`・`benches/` が参考になる)
- HTML レポートと baseline 運用の整備 (CI での artifact 保存、`--save-baseline`) は別途 **1〜2日** (提案)
- gnuplot が無い環境では plotters バックエンドに自動フォールバック [src/lib.rs L94-111] するため、追加の OS 依存はほぼ不要
- 代替と合わせた比較検討: **0.5〜1日**

#### 4.5 代替案 (事実の確認は名称・位置づけのみ、詳細は未検証)

| 代替 | 位置づけ | 適性の差分 (推測) |
|---|---|---|
| 自前 custom bench | `std::time::Instant` を自分で回す | 工数は最小。ただし外れ値・CI・回帰判定を自前実装する必要があり、微妙な差分を見誤る |
| `iai` | Valgrind/callgrind ベースの命令数カウント | **ノイズが原理的に出ない**ため CI 向き。Lang のインタプリタ性能比較に向く。wall-clock より遅い (Valgrind オーバーヘッド)、asm インライン化の影響は受けない (black_box 相当を別途考える必要) |
| `divan` | 軽量・高速なベンチハーネス | criterion と同目的で軽量。report の統計量は簡易で、ブートストラップ CI 相当は持たないと思われる (未検証) |

推奨 (提案): **Rust ライブラリは criterion、インタプリタ/VM のような決定論的命令数比較は iai** の二本建て。Lang コンパイラのエンドツーエンドは自前ハーネス + 本レポートのリライト提案 (§5) で統計部を再利用する形が最も一貫する。

### 5. 既知の脆弱性パターン (一次資料で確認できた範囲)

**重要**: 以下は「CVE/RustSec advisory の有無」ではなく、**コードを読んで確認できた実装上の弱点パターン**である。深刻度はローカルツールという脅威モデルを踏まえた評価 (推測を含む)。CVE データベース/RustSec の照合は未実施 (未検証事項)。

| # | パターン | 該当箇所 | 内容 | 深刻度 (推測) |
|---|---|---|---|---|
| 1 | **統計計算バグ (r²)** | `src/stats/bivariate/regression.rs` L46-51 | `ss_tot = ss_res + (y-y_bar).powi(2)` — `ss_tot` へ累積すべきところを `ss_res` を参照。R² が系統的に過小/不正になる。完全フィット + `y_last == y_bar` で除算ゼロになり得る | 中 (情報の正しさ) |
| 2 | **abstraction 逸脱の unsafe 多用** | `src/stats/univariate/sample.rs` L33, L74, L138; `src/stats/univariate/resamples.rs` L55; `src/stats/mod.rs` L84 | `mem::transmute::<&[A], &Sample<A>>` で型をすり替える。`Sample` の不变条件 (NaN なし・2 要素以上) は `new()` 内の assert のみで担保され、`transmute` 経路では検査されない | 低〜中 (現状は壊れていない) |
| 3 | **HTML エスケープなし** | `src/html/mod.rs` (title/format!), `src/html/*.tt` | tinytemplate は自動エスケープしない。`title` に `BenchmarkId::as_title()` をそのまま埋め込む [src/html/mod.rs の `Context.title`]。`benches/benchmarks/special_characters.rs` は `"*group/"` 等を試すが `<script>` は試していない。ベンチ名由来の文字列が HTML インジェクションになる可能性 | 低 (自分専用レポート) / 中 (レポートを共有する運用) |
| 4 | **サニタイズ対象外のパス連結** | `src/report.rs` L85-111 (`make_filename_safe`) | `? " / \ * < > : | ^` を `_` に置換し長さ切断。`.` と `..` は無対策。`.gitignore`/予約名 (`CON`, `NUL`) 等への対応はなし | 低 |
| 5 | **ディスク由来 JSON の全面信任** | `src/fs.rs` L84-108 (`list_existing_benchmarks`), `src/report.rs` L66-74 | `benchmark.json` を `Deserialize` して `BenchmarkId` ごと復元。`directory_name: "../…"` を書き換えると `path.push(id.as_directory_name())` [src/report.rs L267] で出力ディレクトリ外へ書ける理論値。**ただし対象ファイルは自分の `target/` 配下**であり、書き込み権限がある時点で被害は同等 (推測) | 低 |
| 6 | **NaN / 非有限値の伝搬** | `src/analysis/compare.rs` L86-95; `src/stats/mod.rs` L67 | t 分布から非有限値を「HACK」で除外。`Sample::new` は NaN を panic させる [sample.rs L31]。小さなサンプルで数値不安定になりうる | 低 |
| 7 | **local サーバ (cargo-criterion)** | `src/connection.rs`, `src/lib.rs` L118-124 | `CARGO_CRITERION_PORT` の localhost TCP に接続するだけ。待ち受けは cargo-criterion 側。プロトコルは独自 (認証なし・平文) | 低 (localhost 前提) |
| 8 | **外部プロセス起動** | `src/profiler.rs`, gnuplot バックエンド (`plot/src/proxy.rs`) | 外部プロファイラ / gnuplot を起動。パスは output_directory 由来でサニタイズ済み (項目 4 参照) | 低 |
| 9 | **panic 多用** | 多数 (`Sample::new`, `percentiles.at` の assert, `Estimation::get` の `panic!`) | DoS というより開発時の落とし穴。`lib.rs` は `#![warn(...)]` で、存在しない feature 等はコンパイル時検出 | 低 |

#### よく知られた話題に触れた範囲で「確認できなかった」こと (未検証事項)

- RUSTSEC / CVE の該当有無
- 正規表現 ReDoS (regex は `default-features = false` + `std`。使用箇所は `--filter` のベンチ名フィルタと思われるが未追跡)
- `ciborium` (CBOR) の使用箇所 (connection.rs のシリアライズと推測)
- gnuplot バックエンドに渡すデータのインジェクション (gnuplot のスクリプト的構文に値が入り得るか)

### 6. クリーンルームリライト提案

#### 提案 A (最有力): 統計計算部 `luna-bench-stats`

**対象 (criterion 由来の依存を完全に排除できる自己充足モジュール)**

1. `Sample` — 平均 / 不偏分散 / 標準偏差 / median / percentile (type 7 線形補間) / MAD / SD%
2. `Resamples` — 同サイズ復元抽出 (独自の seeded PRNG を使用し oorandom 非依存にする)
3. `Bootstrap` — 1 変量ブートストラップ (rayon なし・逐次でも並列でも差し替え可能な構造)
4. `Distribution` — パーセンタイル CI / 標準誤差 / p 値 (two-tailed)
5. `Outliers` — Tukey フェンス分類 (5 ラベル)
6. `Slope` — 原点通過 OLS + **修正版 r²**
7. `MixedBootstrap` — t 統計量のプール再抽出
8. `Kde` (任意) — Gaussian + Silverman

**非対象**: プロット (gnuplot/plotters)、HTML レポート、CLI (clap)、ファイル I/O、cargo-criterion 接続、外部プロファイラ、Bencher の計測ループ本体。

**再実装の受け入れ条件案**

| # | 検証項目 | 既知ベクトル (criterion 実装から算出・期待値) | 許容誤差 |
|---|---|---|---|
| A1 | `percentiles.at` 線形補間 | `sample=[1,2,3,4]`, `at(25)` → `1.75`、`at(50)` → `2.5`、`at(75)` → `3.25` | exact (1e-12 相対) |
| A2 | 平均/不偏分散/SD | `[1,2,3,4]` → mean `2.5`, var (n-1) `1.666…`, SD `1.290994…` | 1e-12 相対 |
| A3 | MAD | `[1,2,3,4]` → median 2.5, MAD = `1.4826 * 1.0` = `1.4826` | 1e-9 相対 |
| A4 | Tukey フェンス | `[1,2,3,4,5,100]` → q1 `2.25`, q3 `4.75`, iqr `2.5`,  mild `[-1.5, 8.5]`, severe `[-5.25, 12.25]`、`100` は `HighSevere` | exact |
| A5 | ブートストラップ CI | 固定シード・固定サンプル・固定 nresamples での CI 既知ベクトルを**自前実装のリファレンス実装で確定**してゴールデンファイル化 (criterion の RNG 系列には依存しない) | CI 端が 1e-9 相対以内 |
| A6 | CI の意味論 | 正規分布 `N(μ,σ)` から n=100 を 1000 回サンプリングし、平均の 95% CI が μ を含む割合が **93%〜97%** | 統計許容 |
| A7 | p 値 | 同一サンプル同士の比較で `t = 0`、p 値 > 0.05 | ブル (有意判定なし) |
| A8 | Welch t | `[1,2,3,4]` vs `[1,2,3,4]` → `t = 0`。既知ベクトル: a=`[1,2,3]`, b=`[4,5,6]` は t の符号が負 | exact 1e-12 |
| A9 | slope | `x=[1,2,3,4], y=[2,4,6,8]` → slope `2.0` | exact |
| A10 | **修正版 r²** | 完全線形 `y=2x` → **1.0**。`x=[1,2,3,4], y=[1.1,1.9,3.2,3.8]` → `0.978444` (criterion 0.7.0 は 0.945719 と誤答) | 1e-9 相対 |
| A11 | NaN/有限値 | 全 API が NaN 入力に対して panic または `Option` を返す (無言伝播しない) | 試験で確認 |
| A12 | 決定論性 | 同一 seed → 同一結果 (ブートストラップを含む) | 完全一致 |

#### 提案 B: ハーネス骨格 `luna-bench-harness`

**対象**: warmup (反復倍増で時間上限) → `iteration_counts` (Linear/Flat/Auto) → 計測 → 解析 → baseline 比較 の最小ループ。統計部は提案 A を利用。

**受け入れ条件案**

| # | 検証項目 | 内容 |
|---|---|---|
| B1 | Linear 反復回数 | `met=10ns, n=100, m_ns=5e9` → `total_runs=5050`, `d=ceil(5e9/10/5050)=99004`… といった公式的一致 [src/lib.rs L1393-1399] |
| B2 | Flat 反復回数 | `time_per_sample = m_ns/n`, `iters = max(ceil(time_per_sample/met),1)` の一致 [src/lib.rs L1421-1445] |
| B3 | Auto 選択 | `expected_ns > 2*target` で Flat、そうでなければ Linear [src/lib.rs L1361-1372] |
| B4 | warmup 収束 | 反復 1,2,4,… の倍増で `warm_up_time` 超過後に打ち切り [src/routine.rs L270-282] |
| B5 | Flat モードで slope を作らない | `sampling_mode.is_linear() == false` → slope = None [src/analysis/mod.rs L152-157] |
| B6 | baseline 比較 | `--save-baseline` / `--load-baseline` 相当の保存・再読み込みで結果が再現可能 |
| B7 | CI 実行時間 | 既定設定で 1 ベンチ 30 秒以内 (推奨設定では 5 秒以内) |

## 出典 (URL・commit・ファイルパス)

URL (いずれも読取のみ・ダウンロードのみ):

1. https://github.com/bheisler/criterion.rs — 対象リポジトリ
2. https://api.github.com/repos/bheisler/criterion.rs — pushed_at 2026-04-23 / open_issues 222 / stars 5538 / archived false
3. https://api.github.com/repos/bheisler/criterion.rs/commits?per_page=5 — HEAD `3dbc6c618acb48885066422d81d50729aa17b2b7` (2025-11-29, "Redirect new contributions to Criterion-rs organization (#899)")
4. https://api.github.com/repos/bheisler/criterion.rs/releases?per_page=5 — 空配列 (GitHub Releases 0 件)
5. https://api.github.com/repos/criterion-rs/criterion.rs — 移管先。created 2025-10-22 / pushed_at 2026-10-02 / open_issues 29 / stars 469
6. https://crates.io/api/v1/crates/criterion — default_version 0.8.2 (2026-02-04) / license "Apache-2.0 OR MIT" / 0.7.0 は 2025-07-25・repository=bheisler
7. https://raw.githubusercontent.com/bheisler/criterion.rs/master/src/stats/bivariate/regression.rs — master でも r_squared バグが未修正であることを確認

clone: `git clone --depth 1 --filter=blob:none` → `C:\Users\neko-\AppData\Local\Temp\opencode\criterion` (クローン先はリポジトリ外・一時領域)。**git コマンドは clone 以外一切実行していない** (commit/add/push/checkout/stash 等は未実行)。commit の特定は `.git/HEAD`・`.git/packed-refs` の読み取りと上記 3 の API で実施。

ファイルパス (一次資料・本レポートの統計定義の根拠。行番号は clone 時点の実測):

| 経路 (criterion ルートから) | 参照内容 |
|---|---|
| `Cargo.toml` | L5-7 workspace / L20-33 package (version 0.7.0, rust-version 1.80, license, repository) / L38-53 依存 / L56-74 任意依存 |
| `README.md` | L5-7 criterion-rs 組織への移管告知 |
| `LICENSE-MIT` | L1-25 (Copyright (c) 2014 Jorge Aparicio) |
| `LICENSE-APACHE` | 実在確認 (11,048 B)。条文精査は未実施 |
| `CHANGELOG.md` | 0.7.0 = 2025-07-25 (criterion-plot 版追従のみ) |
| `src/lib.rs` | L94-111 プロットバックエンド自動選択 / L118-124 cargo-criterion / L128-142 出力ディレクトリ / L396-433 既定 config / L1334-1448 SamplingMode・choose_sampling_mode・iteration_counts・recommend_linear_sample_size / L1450+ is_linear・recommend_flat_sample_size |
| `src/routine.rs` | L11-21 Routine trait / L27-81 profile / L83-204 sample (quick mode L92-132 を含む) / L231-256 Function::bench / L258-283 warm_up |
| `src/analysis/mod.rs` | L39-259 common / L112-129 avg_times / L141-157 外れ値分類と回帰 / L268-297 regression / L300-337 estimates / L339-370 baseline コピー |
| `src/analysis/compare.rs` | L16-69 common / L72-98 t_test / L101-143 相対変化推定 |
| `src/stats/univariate/sample.rs` | L17-34 Sample/invariant / L39-105 max/min / L52-56 mean / L64-92 MAD / L113-139 percentiles / L146-199 var/std_dev / L171-180 t / L207-249 bootstrap |
| `src/stats/univariate/percentiles.rs` | L20-38 at_unchecked (補間式) / L45-75 at/iqr/median/quartiles |
| `src/stats/univariate/resamples.rs` | L31-59 next (復元抽出) |
| `src/stats/univariate/outliers/tukey.rs` | L1-38 アルゴリズム doc / L73-97 count / L125-154 index / L210-248 Label / L253-275 classify (フェンス式) |
| `src/stats/univariate/mod.rs` | L29-101 二変量ブートストラップの chunk 分割 |
| `src/stats/univariate/mixed.rs` | L11-43 mixed ブートストラップ (プール再抽出) |
| `src/stats/univariate/kde/mod.rs` | L29-69 Kde::new/estimate / L78-91 Silverman バンド幅 |
| `src/stats/mod.rs` | L42-59 confidence_interval / L63-75 p_value / L96-112 dot/sum / L89-94 Tails |
| `src/stats/bivariate/regression.rs` | L20-28 Slope::fit / **L33-52 r_squared (L48 バグ)** |
| `src/estimate.rs` | L29-44 Estimate/ConfidenceInterval / L46-97 build_estimates / L114-151 Estimates/Distributions |
| `src/report.rs` | L85-111 make_filename_safe / L113-184 BenchmarkId::new (directory_name / title 生成) / L453-484 outliers 表示 / L600-634 比較判定 / L783-795 compare_to_threshold / L706-715 R² 表示 |
| `src/fs.rs` | L11-27 load / L84-108 list_existing_benchmarks |
| `src/csv_report.rs` | L10-20 CsvRow / L79-93 Report 実装 |
| `src/benchmark.rs` | L7-17 BenchmarkConfig / L34-50 to_complete |
| `src/benchmark_group.rs` | L96-214 各種 setter (nresamples 警告 L147-149 を含む) |
| `src/connection.rs` | L349-368 BenchmarkConfig 変換 (cargo-criterion プロトコル) |
| `src/html/mod.rs` | L32-151 Context / IndividualBenchmark / ReportLink / L373-381 r² 使用箇所 |
| `src/html/benchmark_report.html.tt`, `index.html.tt`, `summary_report.html.tt`, `report_link.html.tt` | tinytemplate テンプレート |
| `src/plot/mod.rs` | L14-23 REPORT_STATS / L76-105 Plotter trait |
| `book/src/analysis.md` | L5-10 4 フェーズ / L14-17 warmup / L22-30 measurement / L36-42 外れ値 (非ドロップ明記 L42) / L44-48 線形回帰 / L51-56 comparison |
| `book/src/user_guide/command_line_output.md` | L105 R² の解説文 |
| `book/src/user_guide/known_limitations.md` | L5-14 criterion_main に起因する制約 |
| `.github/workflows/audit.yml` | cargo-audit による依存監査 |
| `benches/benchmarks/special_characters.rs` | 特殊文字ベンチ名のテスト (`"*group/"`) — `<script>` は未試験 |

## 確信度 (high/medium/low) と未検証事項

**high (実装ファイルを直接読んで確認)**

- crate 構成、モジュール分割、依存関係、既定設定値 (sample_size 100 / warm_up_time 3s / measurement_time 5s / nresamples 100000 / confidence_level 0.95 / noise_threshold 0.01 / significance_level 0.05)
- mean / var (不偏) / std_dev / MAD (1.4826 倍) の定義式
- percentile の線形補間式 (type 7 相当)
- 信頼区間がブートストラップ分布の 2.5/97.5 パーセンタイルであること
- 標準誤差がブートストラップ分布の SD であること
- 外れ値が Tukey 法で分類され、**統計から除外されない**こと (book とコードの両方)
- slope が原点通過 OLS (`Σxy/Σx²`) であること
- 「r² を使った sample size 自動調整」が 0.7.0 に存在しないこと (grep 全数確認)
- LICENSE が実ファイルでデュアル (Apache-2.0 OR MIT) であること
- リポジトリが criterion-rs 組織へ移管済みで、bheisler 版の最終リリースが 0.7.0 であること

**medium (コードは読んだが影響範囲の一部は推測)**

- r² バグの影響が「系統的な過小評価」であること (数式導出と数値実験で確認したが、全入力空間での網羅検証は未実施)
- r² バグの完全フィット時のゼロ除算 (未実測)
- `Sum` の `fold` 累積が f32 で問題になる頻度 (未実測)
- HTML インジェクションの実際の到達可能性 (ベンチ名は開発者が指定するものなので、脅威モデル次第)
- CI 実行時間の見積 (構成からの推定、実測なし)
- 代替案 (iai・divan・custom) の詳細差分 (今回スコープ外)

**low (未確認・推測に近い)**

- RUSTSEC/CVE 該当の有無
- `ciborium` の正確な使用箇所
- regex の ReDoS 可能性
- gnuplot バックエンドへの値インジェクション
- criterion-rs/criterion.rs 側で r² バグが修正されているか (今回 0.7.0 と bheisler master のみ確認)

**未検証事項 (明示)**

1. RUSTSEC / CVE / cargo-audit の実行結果
2. criterion-rs/criterion.rs (0.8.x) での統計定義の差分 — r² バグが修正されているか、CI 既定値が変わっていないか
3. 実測ベンチマーク (ビルド・実行未実施。静的解析のみ)
4. `LICENSE-APACHE` の条文精査
5. `projects/software/` 配下の Lang コンパイラが実際にどの程度 Rust から計測可能か (LunaLabs 適性の確定)

## 次アクション

1. **(即・推奨) r² バグの扱い決定**: LunaLabs で統計を再利用する場合、提案 A-10 の「修正版 r²」を仕様として明記し、criterion の報告値をそのまま信用しないこと。上流 (criterion-rs) に issue/PR を送る価値あり (バグは master でも未修正)。
2. **(即) 上位互換の位置づけ整理**: 0.7.0 は bheisler 版最終であり crates.io 最新は 0.8.2。LunaLabs で導入するなら 0.8.x / criterion-rs を基準に再解析すること (差分は統計定義に限定して確認すれば十分と推測)。
3. **(短期) 提案 A のプロトタイプ**: `luna-bench-stats` の percentiles/mean/var/MAD/Tukey/CI/p 値/slope/r² を実装し、A1-A12 の受け入れ条件でテスト。criterion 依存を持たないことで Lang 側への移植性も確保する。
4. **(短期) 選択の意思決定**: Rust ライブラリ = criterion、インタプリタ/VM = iai、コンパイラ E2E = 自前ハーネス + 提案 A の三本建てを Supervisor [kagerou] に確認。
5. **(中期) セキュリティ確認**: cargo-audit / RustSec DB の照合、および `criterion-rs/criterion.rs` 側の変更履歴確認。脅威モデル (レポート共有・CI artifact の扱い) を決めた上で HTML エスケープ要否を判断。
6. **(中期) 実測**: 時間箱の関係で未実施。Lang の代表的ベンチを 1 件選び、criterion の Linear/Flat の実効サンプリングと CI の安定性を実測して、B1-B7 の受け入れ条件に反映。

以上






