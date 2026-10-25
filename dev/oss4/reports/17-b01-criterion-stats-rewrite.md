# 17-b01-criterion-stats-rewrite

- カテゴリ: B (クリーンルームリライト)
- 対象: criterion 0.7.0 統計計算部 (仕様は `07-criterion-analysis.md` §3.1-§3.6 のみ)
- 実施日: 2026/10/11 (02:08 JST 完了)
- 実行者: subagent-B-oss17 (Supervisor [kagerou] 配下・カテゴリ B)
- 成果物: `projects/software/oss4/luna-bench-stats/`

## 要約 (3行以内)

仕様レポート `07-criterion-analysis.md` の §3.1-§3.6 の定義**のみ**を入力とし、criterion 0.7.0 の統計計算部をクリーンルームで再実装した (`luna-bench-stats` 0.1.0)。依存は標準ライブラリのみ・乱数は自前 PCG32・seed 固定で完全再現。受入条件 A1-A12 をすべて満たし、`cargo test` で **85 テスト全通過** (integration 84 + doctest 1)。

## 1. クリーンルーム性の担保

| 項目 | 実態 |
|---|---|
| criterion ソースの参照 | **一切なし**。clone も閲覧も行っていない。入力は仕様レポートの数式・定義・A1-A12 のみ |
| 外部 crate | ゼロ (`Cargo.toml` の `[dependencies]` は空) |
| 乱数 | 自前実装 PCG-XSH-RR (`src/bootstrap.rs::PcgRng`、64bit state / 32bit output、Multiplier 6364136223846793005)。8 段のウォームアップで seed と状態を混合 |
| 決定性 | `PcgRng::new(seed)` は seed だけで完全に決まる。同一 seed → 同一ブートストラップ標本 → 同一 CI (A12) |
| 上流バグ | `r_squared` の `ss_tot` バグは**意図的に混入させていない**。再現用 API も提供しない (A10 で回帰テスト化) |

## 2. 実装内容

### 2.1 ファイル構成

```
projects/software/oss4/luna-bench-stats/
├── Cargo.toml            (crate name: luna-bench-stats, license = "MIT OR Apache-2.0", deps なし)
├── README.md             (目的・用法・仕様の出所・非目標・既知制限)
├── CHANGELOG.md          (0.1.0 初期)
├── src/lib.rs            (公開 API・Result エイリアス・使い方 doctest)
├── src/stats.rs          (§3.1-3.3)
├── src/bootstrap.rs      (§3.4)
├── src/compare.rs        (§3.5)
├── src/regression.rs     (§3.6)
├── tests/stats_tests.rs        (A1, A2, A3, A11 — 22 テスト)
├── tests/outlier_tests.rs      (A4 — 7 テスト)
├── tests/bootstrap_tests.rs    (A5, A6, A12 — 17 テスト)
├── tests/compare_tests.rs      (A7, A8 — 18 テスト)
└── tests/regression_tests.rs   (A9, A10 — 14 テスト)
```

補助ファイル: `Cargo.lock` (cargo 自動生成、依存 0 件)、`target/` (ビルド成果物・**commit 非推奨**)。

### 2.2 仕様項目と実装 API の対応

| 仕様 | 内容 | 実装 |
|---|---|---|
| §3.1 | 平均 `Σx/n` | `stats::mean` / `Sample::mean` |
| §3.1 | 不偏分散 `Σ(x-mean)²/(n-1)` | `stats::var` / `Sample::variance` |
| §3.1 | 標準偏差 `sqrt(var)` | `stats::std_dev` / `Sample::std_dev` |
| §3.1 | 中央値 `at(50)` | `stats::median` / `Sample::median` |
| §3.1 | MAD = `1.4826 × median(|x-median|)` | `stats::mad` / `Sample::mad` (`MAD_SCALE = 1.4826`) |
| §3.1 | MAD% / SD% | `Sample::mad_percent` / `Sample::std_dev_percent` |
| §3.2 | type 7 線形補間 percentile | `stats::percentile` / `Sample::percentile` / `percentile_sorted` |
| §3.2 | 四分位数 `(q1, median, q3)` | `stats::quartiles` / `Sample::quartiles` |
| §3.3 | Tukey フェンス (mild/severe) | `stats::TukeyFences` / `Sample::fences` |
| §3.3 | 5 分類ラベル | `stats::OutlierLabel` (LowSevere/LowMild/NotAnOutlier/HighMild/HighSevere) / `Sample::classify` |
| §3.4 | nresamples 復元抽出 | `bootstrap::bootstrap` (同サイズ・with replacement) |
| §3.4 | 2.5/97.5 パーセンタイル CI | `Distribution::confidence_interval(cl)` (`P(50(1-cl))`, `P(50(1+cl))`) |
| §3.4 | 標準誤差 = ブートストラップ分布の SD | `Distribution::standard_error` (不偏) |
| §3.5 | Welch t `(x̄-ȳ)/sqrt(s²x/nx+s²y/ny)` | `compare::welch_t` |
| §3.5 | mixed ブートストラップ t 分布 | `bootstrap::mixed_bootstrap_t` (プール `n_a+n_b`・先頭 n_a が a・非有限値除外) |
| §3.5 | p 値 `min(hits, n-hits)/n × tails` | `Distribution::p_value(t, Tails)` |
| §3.5 | 相対変化 `a.mean()/b.mean()-1` / `a.median()/b.median()-1` | `compare::relative_change` |
| §3.5 | 相対変化 CI (a は chunk ごとに 1 回・b は反復ごと) | `compare::relative_change_with_ci` (既定 chunk 100) |
| §3.5 | 変化判定 | `compare::Verdict` + `change_verdict` + `compare` |
| §3.6 | slope = `Σxy/Σx²` (原点通過 OLS) | `regression::fit_slope` / `slope` |
| §3.6 | 修正版 r² `1 - Σ(y-mx)²/Σ(y-ȳ)²` | `regression::r_squared` / `SlopeFit::r_squared` |
| §3.6 | slope のブートストラップ分布 | `bootstrap::bootstrap_slope` |

### 2.3 異常系・境界の扱い (A11)

全 fallible API が `Result<T, StatsError>` を返す。パニックせず、NaN を無言で伝搬しない。

| 入力 | 結果 |
|---|---|
| 空サンプル | `StatsError::Empty` |
| 単一値 | `StatsError::TooSmall(1)` |
| NaN / ±inf (位置付き) | `StatsError::NonFinite(index)` |
| `percentile` に `[-0.1, 100.1]`, NaN | `StatsError::InvalidPercentile(p)` |
| `confidence_interval` に `0.0 / 1.0 / 負 / >1 / NaN` | `StatsError::InvalidConfidenceLevel(cl)` |
| `Σx² = 0` (全 x が 0) | `StatsError::Degenerate("sum of squares of x is zero")` |
| `ss_tot = 0` (全 y 同値) | `StatsError::Degenerate("total sum of squares is zero; r^2 undefined")` |
| Welch t の分母 0 | `StatsError::Degenerate("welch-t denominator is zero")` |
| mean/median が 0 の SD%/MAD% | `StatsError::Degenerate(...)` |
| `nresamples = 0` | `StatsError::Empty` |
| 統計量が NaN/inf を返す | `Distribution::new` が `StatsError::NonFinite` |

## 3. テスト結果 (コンソール転記)

環境: WSL Ubuntu-24.04 / cargo 1.99.0 / rustc 1.99.0 / `--offline` (依存 0 件)
実行コマンド:

```text
wsl -d Ubuntu-24.04 -- bash -lc "cd /mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice/projects/software/oss4/luna-bench-stats && cargo test --offline"
```

### 3.1 全体

```text
$ cargo test --offline
   Compiling luna-bench-stats v0.1.0 (/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice/projects/software/oss4/luna-bench-stats)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 4.12s
     Running unittests src/lib.rs (target/debug/deps/luna_bench_stats-e2e1106f571523e1)

running 6 tests
test regression::tests::known_vectors ... ok
test bootstrap::tests::rng_is_deterministic_and_in_range ... ok
test stats::tests::free_functions_match_spec_vectors ... ok
test compare::tests::welch_t_sign ... ok
test stats::tests::rejects_bad_inputs ... ok
test bootstrap::tests::resample_preserves_size_and_domain ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests/bootstrap_tests.rs (target/debug/deps/bootstrap_tests-6fc4b97ffa064e38)

running 17 tests
test a5_zero_nresamples_is_rejected ... ok
test a5_distribution_rejects_non_finite_statistic_values ... ok
test a5_confidence_level_validation ... ok
test a5_ci_endpoints_follow_percentile_formula ... ok
test a12_different_seed_gives_different_results ... ok
test mixed_bootstrap_all_identical_population_is_degenerate ... ok
test a12_bootstrap_slope_and_mixed_are_deterministic ... ok
test mixed_bootstrap_keeps_only_finite_t ... ok
test a5_bootstrap_of_mean_approaches_sample_mean ... ok
test a6_wider_level_covers_more ... ok
test a12_same_seed_gives_identical_results ... ok
test a5_standard_error_matches_bootstrap_distribution_sd ... ok
test a12_full_compare_pipeline_is_deterministic ... ok
test a5_golden_median_vector ... ok
test a5_golden_bootstrap_ci_vector ... ok
test t_test_and_relative_change_smoke ... ok
test a6_confidence_interval_coverage ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 15.83s

     Running tests/compare_tests.rs (target/debug/deps/compare_tests-de9fc1ef1bf09ff2)

running 18 tests
test a8_welch_t_symmetry ... ok
test a8_welch_t_known_vector_sign_is_negative ... ok
test a8_welch_t_rejects_zero_variance_pair ... ok
test median_matches_percentile_50 ... ok
test a8_welch_t_formula_matches_manual_computation ... ok
test a8_welch_t_identical_samples_is_zero ... ok
test p_value_rejects_non_finite_t ... ok
test relative_change_ci_validation ... ok
test relative_change_negative_for_improvement ... ok
test relative_change_point_estimates ... ok
test relative_change_ci_contain_point_estimate ... ok
test relative_change_rejects_zero_baseline ... ok
test verdict_improved_regressed_and_within_noise ... ok
test a7_identical_samples_are_not_significant ... ok
test verdict_no_change_when_not_significant ... ok
test a7_large_shift_is_significant ... ok
test compare_pipeline_end_to_end ... ok
test a7_same_distribution_samples_are_not_significant ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s

     Running tests/outlier_tests.rs (target/debug/deps/outlier_tests-eede73d7a5ee186e)

running 7 tests
test a4_all_five_labels_are_reachable ... ok
test a4_no_outliers_when_iqr_is_zero ... ok
test a4_tukey_fences_known_vector ... ok
test a4_classifies_100_as_high_severe ... ok
test a4_label_boundaries_are_half_open ... ok
test a4_classify_rejects_nan ... ok
test a4_classify_preserves_input_order ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests/regression_tests.rs (target/debug/deps/regression_tests-f26139de124e6d92)

running 14 tests
test a10_corrected_r_squared_known_vector ... ok
test a10_flat_data_gives_undefined_r_squared ... ok
test a10_does_not_reproduce_upstream_buggy_value ... ok
test a10_perfect_fit_gives_r_squared_one ... ok
test a10_r_squared_may_be_negative_for_poor_fit ... ok
test a10_scaling_invariance ... ok
test a10_ss_tot_uses_y_mean_not_ss_res ... ok
test a9_slope_intermediate_quantities ... ok
test a9_slope_known_vector ... ok
test a9_slope_known_vector_two ... ok
test a9_slope_perfect_fit_has_zero_residuals ... ok
test a9_slope_rejects_bad_inputs ... ok
test a9_slope_rejects_zero_xx ... ok
test a9_slope_through_origin_only ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running tests/stats_tests.rs (target/debug/deps/stats_tests-6ce627a3642d32ec)

running 22 tests
test a11_two_element_sample_is_accepted ... ok
test a11_nan_and_infinite_are_rejected ... ok
test a11_empty_and_single_value_are_rejected ... ok
test a1_percentile_boundary_p0_and_p100 ... ok
test a1_percentile_deciles_ten_points ... ok
test a1_percentile_linear_interpolation_known_vector ... ok
test a11_error_type_is_a_std_error ... ok
test a1_percentile_rejects_out_of_range_p ... ok
test a1_percentile_unsorted_input_is_sorted_internally ... ok
test a1_percentile_median_matches_even_odd_lengths ... ok
test a1_quartiles_are_ordered ... ok
test a2_mean_variance_std_dev ... ok
test a2_percentage_helpers_reject_zero_denominator ... ok
test a2_sample_agrees_with_free_functions ... ok
test a2_std_dev_percent_and_mad_percent ... ok
test a2_variance_is_unbiased_not_population ... ok
test a2_variance_of_constant_sample_is_zero ... ok
test a3_mad_is_robust_to_outlier ... ok
test a3_mad_known_vector ... ok
test a3_mad_uses_multiplier_constant ... ok
test outlier_label_ordering_and_display ... ok
test sample_accessors_are_consistent ... ok

test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

   Doc-tests luna_bench_stats

running 1 test
test src/lib.rs - (line 29) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s

### exit code: 0
```

合計: **85 passed / 0 failed** (unit 6 + bootstrap 17 + compare 18 + outlier 7 + regression 14 + stats 22 + doctest 1)。
警告ゼロ。

### 3.2 A6 (CI の意味論) の実測値

```text
$ cargo test --offline --test bootstrap_tests a6_confidence_interval_coverage -- --nocapture
A6 coverage = 943/1000 = 0.9430
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 16 filtered out; finished in 15.72s
```

条件: `N(μ=100, σ=5)` から `n=100` を 1000 回サンプリング、各回で nresamples=500 の
ブートストラップ 95% CI を作り、母平均 μ を含む割合を測定 (seed 0xA6C02424 で固定)。
結果 **94.30%** は許容帯 **93%-97%** の中央付近。

## 4. 受入条件 A1-A12 達成状況

| # | 検証項目 | 仕様の要求 | 実装 / テスト | 結果 |
|---|---|---|---|---|
| A1 | `percentiles.at` 線形補間 | `[1,2,3,4]` で at(25)=1.75・at(50)=2.5・at(75)=3.25、許容 1e-12 相対 | `percentile_sorted` / `stats_tests::a1_percentile_linear_interpolation_known_vector` ほか 7 件 | **達成** (厳密一致) |
| A2 | 平均/不偏分散/SD | mean 2.5・var (n-1) 1.666…・SD 1.290994…、許容 1e-12 相対 | `stats_tests::a2_mean_variance_std_dev`・`a2_variance_is_unbiased_not_population` ほか | **達成**。母分散 (n 割り) 1.25 ではないことも明示テスト |
| A3 | MAD | `1.4826 × 1.0 = 1.4826`、許容 1e-9 相対 | `stats_tests::a3_mad_known_vector`・`a3_mad_uses_multiplier_constant` | **達成** (1e-12 以内) |
| A4 | Tukey フェンス | `[1,2,3,4,5,100]` で q1 2.25・q3 4.75・iqr 2.5・mild [-1.5, 8.5]・severe [-5.25, 12.25]・100 は HighSevere | `outlier_tests::a4_tukey_fences_known_vector`・`a4_classifies_100_as_high_severe` | **達成** (厳密一致) |
| A5 | ブートストラップ CI | 固定 seed・固定サンプル・固定 nresamples のゴールデンベクトル、CI 端が 1e-9 相対以内 | `bootstrap_tests::a5_golden_bootstrap_ci_vector`・`a5_golden_median_vector` | **達成** (自前リファレンス実装で確定したゴールデンベクトル、完全一致)。下記 §4.1 |
| A6 | CI の意味論 | 95% CI が μ を含む割合が 93%-97% | `bootstrap_tests::a6_confidence_interval_coverage` | **達成 (94.30%)** |
| A7 | p 値 | 同一サンプル同士で t=0・p>0.05 | `compare_tests::a7_identical_samples_are_not_significant` | **達成** (t=0 厳密、p≈1.0) |
| A8 | Welch t | `[1,2,3,4]` vs `[1,2,3,4]` → t=0。`[1,2,3]` vs `[4,5,6]` は符号が負、1e-12 | `compare_tests::a8_welch_t_identical_samples_is_zero`・`a8_welch_t_known_vector_sign_is_negative` | **達成** (t=0 厳密、既知ベクトルは `-3/sqrt(2/3)` を 1e-12 内で一致) |
| A9 | slope | `x=[1,2,3,4], y=[2,4,6,8]` → slope 2.0、限定 | `regression_tests::a9_slope_known_vector`・`a9_slope_intermediate_quantities` | **達成** (60/30 = 2.0 厳密) |
| A10 | **修正版 r²** | 完全線形 `y=2x` → 1.0。`y=[1.1,1.9,3.2,3.8]` → 0.978444、1e-9 相対 | `regression_tests::a10_perfect_fit_gives_r_squared_one`・`a10_corrected_r_squared_known_vector` | **達成** (1e-12 以内)。上流の誤答 0.945719 とは 3e-2 以上ずれることも回帰テスト |
| A11 | NaN/有限値 | 全 API が NaN 入力に対して panic または Option を返す | `stats_tests::a11_*` ほか全テストファイル | **達成** (`Result<_, StatsError>`、パニックなし・無言伝搬なし、位置情報付きエラー) |
| A12 | 決定論 | 同一 seed → 同一結果 (ブートストラップを含む) | `bootstrap_tests::a12_same_seed_gives_identical_results` ほか 4 件 | **達成** (完全一致。compare パイプライン全体でも一致) |

付随して仕様 §3.5 の判定規則、§3.4 の p 値・標準誤差、§3.6 の slope ブートストラップ、
境界 (p=0/100, cl の端点, 四分位境界) もテストする。B1-B7 はカテゴリ B のハーネス骨格
(`luna-bench-harness`) 側の範囲であり本クレートの対象外。

### 4.1 A5 ゴールデンベクトル (本実装で確定した値)

入力: `x = [1.0, 2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 5.0, 6.0, 7.0, 9.0, 12.0]` (n=12)
統計量: `mean`、nresamples 10000、seed `0xC0FFEE`、信頼水準 0.95、PRNG = `PcgRng` (自前)。

| 量 | 値 (完全一致する 17 桁) |
|---|---|
| CI lower | `3.37500000000000000` |
| CI upper | `6.79166666666666696` |
| 標準誤差 | `0.86941111379526670` |
| 分布の percentile 50 | `4.91666666666666696` |

上記の検証のために同一条件での厳密性も確認している: 標本不偏 SD = 3.144、正規近似 SE = 3.144/√12
= 0.908 に対しブートストラップ SE = 0.869 (数値的に妥当)。

## 5. 既知制限

1. **乱数系列は upstream criterion と一致しない**。自前 PCG32 を使うため、同じ seed でも upstream とは
   別のブートストラップ標本になる。したがって CI の値が上流とビット単位で一致することは目的としていない。
   一致性は A5 の自前ゴールデンベクトルと A12 の決定論性で保証する。A5 の要件も
   「criterion の RNG 系列には依存しない」ことを明示している。
2. **相対変化のブートストラップ chunk サイズ**。仕様 §3.5 は「a のリサンプルは chunk ごとに 1 回、
   b は反復ごとに再抽出」とだけ書いており数値規定がない。既定 `DEFAULT_CHUNK_SIZE = 100` を採用
   (API で変更可)。chunk サイズを変えると CI は統計的に動くが A12 の決定論性は保たれる。
3. **Welch-Satterthwaite の自由度は出力しない**。仕様 §3.5 に定義がないため。
4. **標準誤差は不偏 (n-1) SD**。母 SD ではない。リサンプル数が大きいので差は無視できる。
5. **外れ値は分類のみ**。仕様 §3.3 のとおり統計計算からは除外しない (仕様どおりの挙動)。
6. **平均・分散・和は素直な累積** (Kahan 補正なし)。仕様 §3.1 の記載どおり。f32 ではなく
   `f64` を使用するため影響は小さい。
7. **r² は負値になり得る**。原点通過直線が平均直線より悪い場合 `1 - ss_res/ss_tot` は負になる
   (数学的に正しい挙動。テストで固定)。
8. **未実装**: KDE (§3.7、推定値計算には使われない補助)、ブートストラップ並列化 (rayon 等)、
   BCa / Studentized 補正付き CI、criterion の `Distribution` の片側 p 値のより厳密な取り扱い。
9. **完全フィット + `y_last == y_bar`**。仕様レポートが「上流で除算ゼロになり得る (未実測・推測)」
   としていたケース。修正版では完全フィット時 `ss_tot > 0` なので r² = 1.0 が得られ、
   `ss_tot = 0` (全 y 同値) のみ `Degenerate` を返す。
10. `target/` が生成される。commit 対象から外すこと (`.gitignore` 未整備)。
11. `Cargo.lock` が生成される。ライブラリクレートなので commit 方針は Supervisor 判断。

## 6. 次アクション

1. **(即) Supervisor [kagerou] による commit**。対象は `projects/software/oss4/luna-bench-stats/` と本レポート。
   `target/` は除外すること。ライセンス表記 `MIT OR Apache-2.0` の確定 (criterion 0.7.0 と同じ
   デュアル表記)。MIT 側を選ぶ場合は著作権表示の扱いを決める必要がある。
2. **(即) 上流 (criterion-rs) への issue/PR 判断**。§3.6 の `ss_tot` バグは master でも未修正。
   本クレートの A10 テストを "corrected r²" のエビデンスとして添付できる。
3. **(短期) `luna-bench-harness` (提案 B) の実装**。warmup → `iteration_counts`
   (Linear/Flat/Auto) → 計測 → `luna-bench-stats` による解析 → baseline 比較。
   B1-B7 の受入条件でテストする。B6 (baseline 比較) は `Sample`/`Estimate` 相当の
   直列化が必要なので JSON 形式を別途仕様化する必要がある。
4. **(短期) criterion 0.8.x / criterion-rs 側との統計定義の差分確認**。本クレートは
   0.7.0 ベースの仕様から実装している。0.8.x で `r_squared` が修正されているか、
   CI 既定値・percentile 定義が変わっていないかを確認し、必要なら差分を記録する。
5. **(中期) 性能**。ブートストラップは逐次実装のみ。nresamples=100,000 は debug ビルドで
   秒単位かかる。実運用サイズでは `--release` または chunk 並列化を検討する。
6. **(中期) 実測**。Lang コンパイラ・Rust ライブラリの代表ベンチを 1 件選び、
   統計部の数値安定性 (特に相対変化 CI と noise_threshold 判定) を実測する。

## 出典

- 仕様 (唯一の入力): `projects/software/oss4/reports/07-criterion-analysis.md` §3.1-§3.6、受入条件 A1-A12
  (レポート末尾「提案 A (最有力): 統計計算部 `luna-bench-stats`」)
- criterion のソースコード: 参照・clone いずれも行っていない
- 外部資料: なし (依存クレートゼロ、Web 検索なし)
