//! 変化検出: Welch の t・mixed ブートストラップ p 値・相対変化・変化判定。
//!
//! 仕様: `projects/software/oss4/reports/07-criterion-analysis.md` §3.5
//! - Welch の t: `t = (x_bar - y_bar) / sqrt(s2_x/n_x + s2_y/n_y)` (`s2` は不偏分散)
//! - p 値: mixed ブートストラップ分布に対して
//!   `hits = |{x in dist : x < t}|`, `p = min(hits, n - hits)/n * tails`
//! - 相対変化の点推定: `mean: a.mean()/b.mean() - 1`, `median: a.median()/b.median() - 1`
//! - 相対変化 CI: 二変量ブートストラップ (a は chunk ごとに 1 回・b は反復ごとに再抽出)
//! - 判定: `different = p < significance_level` のとき相対変化 CI と `noise_threshold` を比較し
//!   `lb < -noise && ub < -noise` → improved / `lb > noise && ub > noise` → regressed /
//!   それ以外 → within noise threshold
//!
//! クリーンルーム実装: 上記レポートに書かれた定義のみを使用した。

use crate::bootstrap::{
    bivariate_bootstrap_ratio, mixed_bootstrap_t, ConfidenceInterval, Distribution, Tails,
};
use crate::stats::{Sample, StatsError};
use crate::Result;

/// Welch の t 統計量 (仕様 §3.5)。
pub fn welch_t(a: &Sample, b: &Sample) -> Result<f64> {
    let s2a = a.variance()?;
    let s2b = b.variance()?;
    let na = a.len() as f64;
    let nb = b.len() as f64;
    let var_a = s2a / na;
    let var_b = s2b / nb;
    let denom = (var_a + var_b).sqrt();
    if !denom.is_finite() || denom == 0.0 {
        return Err(StatsError::Degenerate("welch-t denominator is zero"));
    }
    Ok((a.mean()? - b.mean()?) / denom)
}

/// t 検定の結果 (仕様 §3.5)。
#[derive(Clone, Debug, PartialEq)]
pub struct TTest {
    /// Welch の t 統計量。
    pub t: f64,
    /// mixed ブートストラップによる p 値。
    pub p_value: f64,
    /// p 値計算に使った有効なブートストラップサンプル数。
    pub distribution_size: usize,
}

/// t 検定。`tails` で片側/両側を選ぶ (仕様 §3.5)。
pub fn t_test(a: &Sample, b: &Sample, nresamples: usize, seed: u64, tails: Tails) -> Result<TTest> {
    let t = welch_t(a, b)?;
    let dist = mixed_bootstrap_t(a, b, nresamples, seed)?;
    let p_value = dist.p_value(t, tails)?;
    Ok(TTest {
        t,
        p_value,
        distribution_size: dist.len(),
    })
}

/// 相対変化の二変量ブートストラップ既定 chunk サイズ。
///
/// 仕様には「a のリサンプルは chunk ごとに 1 回」としか書かれておらず、数値規定がない。
/// 既定値として 100 を採用する (既知制限)。
pub const DEFAULT_CHUNK_SIZE: usize = 100;

/// 相対変化の点推定 (仕様 §3.5)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RelativeChangePoint {
    /// `a.mean()/b.mean() - 1`
    pub mean_change: f64,
    /// `a.median()/b.median() - 1`
    pub median_change: f64,
}

/// 相対変化の点推定のみを計算する (仕様 §3.5)。
pub fn relative_change(a: &Sample, b: &Sample) -> Result<RelativeChangePoint> {
    let am = a.mean()?;
    let bm = b.mean()?;
    let amd = a.median()?;
    let bmd = b.median()?;
    if bm == 0.0 {
        return Err(StatsError::Degenerate("baseline mean is zero"));
    }
    if bmd == 0.0 {
        return Err(StatsError::Degenerate("baseline median is zero"));
    }
    Ok(RelativeChangePoint {
        mean_change: am / bm - 1.0,
        median_change: amd / bmd - 1.0,
    })
}

/// 相対変化の点推定 + ブートストラップ CI (仕様 §3.5)。
#[derive(Clone, Debug, PartialEq)]
pub struct RelativeChangeEstimate {
    pub point: RelativeChangePoint,
    pub mean_change: f64,
    pub median_change: f64,
    pub mean_ci: ConfidenceInterval,
    pub median_ci: ConfidenceInterval,
    pub nresamples: usize,
}

/// 相対変化を点推定と CI 付きで得る (仕様 §3.5)。
///
/// 統計量は `sa/sb - 1`。`a` のリサンプルは `chunk_size` 反復ごとに 1 回引き直す。
pub fn relative_change_with_ci(
    a: &Sample,
    b: &Sample,
    nresamples: usize,
    seed: u64,
    cl: f64,
    chunk_size: usize,
) -> Result<RelativeChangeEstimate> {
    let point = relative_change(a, b)?;
    let mean_dist = bivariate_bootstrap_ratio(
        a,
        b,
        nresamples,
        seed,
        chunk_size,
        |s| s.mean().unwrap_or(f64::NAN),
        |s| s.mean().unwrap_or(f64::NAN),
    )?;
    let median_dist = bivariate_bootstrap_ratio(
        a,
        b,
        nresamples,
        seed ^ 0x0BAD_C0DE_5EED_0001,
        chunk_size,
        |s| s.median().unwrap_or(f64::NAN),
        |s| s.median().unwrap_or(f64::NAN),
    )?;
    Ok(RelativeChangeEstimate {
        point,
        mean_change: point.mean_change,
        median_change: point.median_change,
        mean_ci: mean_dist.confidence_interval(cl)?,
        median_ci: median_dist.confidence_interval(cl)?,
        nresamples: mean_dist.len(),
    })
}

/// 変化判定の結果 (仕様 §3.5 の `different_mean` ロジック)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// p 値が有意水準以上。「No change in performance detected.」
    NoChange,
    /// CI の両端が `-noise` より小さい → 性能改善。
    Improved,
    /// CI の両端が `+noise` より大きい → 性能劣化。
    Regressed,
    /// 有意だがノイズ閾値内。「Change within noise threshold.」
    WithinNoiseThreshold,
}

impl Verdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::NoChange => "NoChange",
            Verdict::Improved => "Improved",
            Verdict::Regressed => "Regressed",
            Verdict::WithinNoiseThreshold => "WithinNoiseThreshold",
        }
    }
}

impl std::fmt::Display for Verdict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 旧名 (エイリアス)。[`Verdict`] を参照。
pub type Change = Verdict;

/// 仕様 §3.5 の判定規則をそのまま適用する。
pub fn change_verdict(
    p_value: f64,
    significance_level: f64,
    ci: &ConfidenceInterval,
    noise_threshold: f64,
) -> Verdict {
    if !(p_value < significance_level) {
        return Verdict::NoChange;
    }
    if ci.lower < -noise_threshold && ci.upper < -noise_threshold {
        Verdict::Improved
    } else if ci.lower > noise_threshold && ci.upper > noise_threshold {
        Verdict::Regressed
    } else {
        Verdict::WithinNoiseThreshold
    }
}

/// 2 サンプル比較の全結果 (仕様 §3.5)。
#[derive(Clone, Debug, PartialEq)]
pub struct Comparison {
    pub t_test: TTest,
    pub relative: RelativeChangeEstimate,
    pub verdict: Verdict,
}

/// t 検定と相対変化をまとめて実行する (仕様 §3.5)。
pub fn compare(
    a: &Sample,
    b: &Sample,
    nresamples: usize,
    seed: u64,
    cl: f64,
    significance_level: f64,
    noise_threshold: f64,
    tails: Tails,
) -> Result<Comparison> {
    let t = t_test(a, b, nresamples, seed, tails)?;
    let relative = relative_change_with_ci(
        a,
        b,
        nresamples,
        seed,
        cl,
        DEFAULT_CHUNK_SIZE,
    )?;
    let verdict = change_verdict(t.p_value, significance_level, &relative.mean_ci, noise_threshold);
    Ok(Comparison {
        t_test: t,
        relative,
        verdict,
    })
}

// ---------------------------------------------------------------------------
// 比較用ヘルパー: 分布からの直接判定
// ---------------------------------------------------------------------------

/// 分布の CI とノイズ閾値の関係だけから判定する (仕様 §3.5 の `compare_to_threshold` 相当)。
pub fn verdict_from_ci(ci: &ConfidenceInterval, noise_threshold: f64) -> Verdict {
    if ci.lower < -noise_threshold && ci.upper < -noise_threshold {
        Verdict::Improved
    } else if ci.lower > noise_threshold && ci.upper > noise_threshold {
        Verdict::Regressed
    } else {
        Verdict::WithinNoiseThreshold
    }
}

impl Distribution {
    /// 便宜メソッド: CI と有意水準・ノイズ閾値から変化判定する (仕様 §3.5)。
    pub fn verdict(
        &self,
        p_value: f64,
        significance_level: f64,
        noise_threshold: f64,
    ) -> Result<Verdict> {
        let ci = self.confidence_interval(0.95)?;
        Ok(change_verdict(
            p_value,
            significance_level,
            &ci,
            noise_threshold,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn welch_t_sign() {
        let a = Sample::new(vec![1.0, 2.0, 3.0]).unwrap();
        let b = Sample::new(vec![4.0, 5.0, 6.0]).unwrap();
        assert!(welch_t(&a, &b).unwrap() < 0.0);
        assert_eq!(welch_t(&a, &a).unwrap(), 0.0);
    }
}
