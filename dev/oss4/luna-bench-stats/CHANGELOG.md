# CHANGELOG

このプロジェクトの変更履歴 (追記専用・過去行は修正しない)。
記載は 0.1.0 の初期実装に対してのみ。commit は Supervisor [kagerou] が行う。

## 0.1.0 - 2026/10/11

### Added

- `src/lib.rs` — クレートルート。モジュール再エクスポート、`StatsError`、`Result` エイリアス、使い方 doctest。
- `src/stats.rs` (仕様 §3.1-§3.3)
  - `Sample`: 有限値・要素数 2 以上を保証する 1 変量サンプル。
  - `mean` / `var` (不偏) / `std_dev` / `median` / `percentile` / `quartiles` / `mad` / SD% / MAD%。
  - `percentile_sorted` / `percentile`: type 7 線形補間 (Excel `PERCENTILE.INC` と同型)。
  - `TukeyFences` / `OutlierLabel` (5 値) / `classify` / `classify_outliers` / `non_outlier_count`。
  - `StatsError` (Empty / TooSmall / NonFinite / InvalidPercentile / InvalidConfidenceLevel / Degenerate)。
- `src/bootstrap.rs` (仕様 §3.4)
  - `PcgRng`: 自前実装の PCG-XSH-RR (64bit state / 32bit output)。外部 crate 非依存。
  - `bootstrap`: 同サイズ復元抽出リサンプルによる 1 変量ブートストラップ。
  - `Distribution`: `confidence_interval` (percentile 法) / `standard_error` / `p_value` / `point_estimate`。
  - `ConfidenceInterval`, `Tails` (One / Two)。
  - `mixed_bootstrap_t`: プール再抽出による t 分布 (非有限値は除外)。
  - `bootstrap_slope`: `(x, y)` 対の復元抽出による slope 分布。
  - `bivariate_bootstrap_ratio` (crate 内) : 相対変化用の二変量ブートストラップ。
- `src/compare.rs` (仕様 §3.5)
  - `welch_t`, `t_test`, `TTest`。
  - `relative_change`, `RelativeChangePoint`, `relative_change_with_ci`, `RelativeChangeEstimate`。
  - `Verdict` (NoChange / Improved / Regressed / WithinNoiseThreshold), `Change` エイリアス。
  - `change_verdict`, `verdict_from_ci`, `compare`, `Comparison`。
  - `DEFAULT_CHUNK_SIZE = 100`。
- `src/regression.rs` (仕様 §3.6)
  - `fit_slope`: 原点通過 OLS (`m = Σxy/Σx²`) + **修正版 r²** (`ss_tot = Σ(y - ȳ)²`)。
  - `slope`, `r_squared`, `SlopeFit` (slope / r_squared / s_xy / s_xx / ss_res / ss_tot)。
  - 上流 0.7.0 の `ss_tot` バグは混入させていない。再現用 API も提供しない。
- `tests/`
  - `stats_tests.rs` (A1, A2, A3, A11, 正常系・異常系・境界)
  - `outlier_tests.rs` (A4)
  - `bootstrap_tests.rs` (A5, A6, A12, p 値検証)
  - `compare_tests.rs` (A7, A8, 相対変化・変化判定)
  - `regression_tests.rs` (A9, A10, 上流バグ非再現の回帰テスト)

### Notes

- 受入条件 A1-A12 全項目をカバーし、`cargo test` で 84 テスト全通過。
- A6 カバレッジ (n=100, nresamples=500, 1000 試行, seed 0xA6C02424) = 943/1000 = 94.30%
  (許容帯 93%-97% 内)。
- 乱数系列は自前実装のため upstream criterion とは一致しない (既知制限)。決定性は自前 seed で保証。
- 非目標: プロット / HTML レポート / CLI / ファイル I/O / Bencher 計測ループ / KDE / 並列化 / BCa・Studentized CI。
