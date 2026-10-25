//! # luna-bench-stats
//!
//! Criterion 0.7.0 の統計計算部を、**仕様のみから独立に再実装**したクレート。
//!
//! ## 出典 (唯一の仕様源)
//!
//! 数式・定義はすべて `projects/software/oss4/reports/07-criterion-analysis.md` の SS3 に列挙された
//! 定義 (および同レポート末尾の受入条件 A1-A12) にのみ基づく。criterion のソースコードは
//! 一切読んでいない (クリーンルーム)。
//!
//! ## モジュール
//!
//! | モジュール | 仕様 | 内容 |
//! |---|---|---|
//! | [`stats`] | SS3.1-3.3 | 平均 / 不偏分散 / 標準偏差 / MAD / percentile (type 7) / Tukey フェンス分類 |
//! | [`bootstrap`] | SS3.4 | 復元抽出リサンプル / パーセンタイル CI / 標準誤差 / p 値 / mixed ブートストラップ |
//! | [`compare`] | SS3.5 | Welch の t / mixed bootstrap p 値 / 相対変化 / 変化判定 |
//! | [`regression`] | SS3.6 | 原点通過 OLS の slope と**修正版 r2** |
//!
//! ## 設計原則
//!
//! - 依存は標準ライブラリのみ (外部 crate ゼロ)。
//! - 乱数は自前実装の PCG32 ([`bootstrap::PcgRng`])。seed 固定で完全に再現可能 (A12)。
//! - NaN / 無限 / 空 / 単一値はすべて `Result` / [`stats::StatsError`] で明示的に返す。
//!   パニックも無言の NaN 伝搬もしない (A11)。
//!
//! ## Example
//!
//! ```
//! use luna_bench_stats::bootstrap::{bootstrap, Tails};
//! use luna_bench_stats::compare::compare;
//! use luna_bench_stats::regression::fit_slope;
//! use luna_bench_stats::stats::Sample;
//!
//! # fn main() -> Result<(), luna_bench_stats::StatsError> {
//! let s = Sample::new(vec![1.0, 2.0, 2.5, 3.0, 3.5, 4.0])?;
//! assert_eq!(s.mean()?, 8.0 / 3.0);
//! assert_eq!(s.median()?, 2.75);
//! assert_eq!(s.mad()?, 1.4826 * 0.75);
//!
//! // Tukey 分類 (分類のみ・統計からは除外しない)
//! assert!(s.classify()?.iter().all(|l| !l.is_outlier()));
//!
//! // ブートストラップ 95% CI
//! let dist = bootstrap(&s, 500, 0xC0FFEE, |x| x.mean().unwrap())?;
//! let ci = dist.confidence_interval(0.95)?;
//! assert!(ci.lower <= s.mean()?);
//! assert!(ci.upper >= s.mean()?);
//! assert!(dist.standard_error()? > 0.0);
//!
//! // 比較 (Welch t + 相対変化)
//! let b = Sample::new(vec![1.1, 2.2, 2.75, 3.3, 3.85, 4.4])?;
//! let c = compare(&s, &b, 500, 1, 0.95, 0.05, 0.01, Tails::Two)?;
//! assert!(c.t_test.t.is_finite());
//! assert!(c.relative.mean_change < 0.0);
//!
//! // 回帰 (原点通過 OLS + 修正版 r2)
//! let f = fit_slope(&[(1.0, 1.1), (2.0, 1.9), (3.0, 3.2), (4.0, 3.8)])?;
//! assert!((f.slope - 0.99).abs() < 1e-12);
//! assert!((f.r_squared - 0.978_444_444_444_444_5).abs() < 1e-12);
//! # Ok(())
//! # }
//! ```

pub mod bootstrap;
pub mod compare;
pub mod regression;
pub mod stats;

pub use bootstrap::{
    bootstrap, bootstrap_slope, mixed_bootstrap_t, ConfidenceInterval, Distribution, PcgRng, Tails,
};
pub use compare::{
    change_verdict, compare, relative_change, relative_change_with_ci, t_test, Comparison,
    RelativeChangeEstimate, TTest, Verdict,
};
pub use regression::{fit_slope, r_squared, slope, SlopeFit};
pub use stats::{
    classify_outliers, mad, mean, median, percentile, percentile_sorted, quartiles, std_dev, var,
    OutlierLabel, Sample, StatsError, TukeyFences, MAD_SCALE,
};

/// エラー型のエイリアス。
pub type Result<T> = std::result::Result<T, StatsError>;
