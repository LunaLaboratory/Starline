//! ブートストラップ: 復元抽出リサンプル・パーセンタイル CI・標準誤差・p 値・mixed ブートストラップ。
//!
//! 仕様: `projects/software/oss4/reports/07-criterion-analysis.md` §3.4
//! - リサンプル: 母サンプルから**同サイズ n を復元抽出 (with replacement)**、1 リサンプルにつき n 回抽定。
//! - 信頼区間 (基本・percentile 法): `lb = P(50*(1-cl))`, `ub = P(50*(1+cl))` (`cl=0.95` → 2.5 / 97.5)。
//! - 標準誤差 = ブートストラップ分布自体の標準偏差。
//! - p 値: `hits = |{x in dist : x < t}|`, `p = min(hits, n - hits) / n * tails`。
//! - mixed: 2 サンプルをプールして `n_a + n_b` サイズで復元抽出し、先頭 `n_a` を a・残りを b とする。
//!
//! 乱数は外部 crate に依存しない自前実装の PCG32 ([`PcgRng`])。
//! seed を固定すれば結果は完全に再現可能 (受入条件 A12)。

use crate::compare::welch_t;
use crate::regression::fit_slope;
use crate::stats::{percentile_sorted, Sample, StatsError};
use crate::Result;

/// PCG-XSH-RR (64bit state / 32bit output)。
///
/// Multiplier = 6364136223846793005 は PCG の標準的な値。
/// クリーンルーム要件「外部 crate の RNG を使わない」を満たす自前実装。
#[derive(Clone, Debug)]
pub struct PcgRng {
    state: u64,
    inc: u64,
}

const PCG_MULTIPLIER: u64 = 6364136223846793005;

impl PcgRng {
    /// seed から決定的に生成する。
    pub fn new(seed: u64) -> Self {
        let inc = (seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) << 1) | 1;
        let mut state = seed ^ 0x853C_49E6_748F_EA9B;
        // ウォームアップ: 低次の相関を落とす
        for _ in 0..8 {
            state = state.wrapping_mul(PCG_MULTIPLIER).wrapping_add(inc);
        }
        PcgRng { state, inc }
    }

    /// 次の 32 bit 出力 (PCG-XSH-RR permutation)。
    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(PCG_MULTIPLIER).wrapping_add(self.inc);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xorshifted.rotate_right(rot)
    }

    /// 次の 64 bit 出力 (32 bit 出力 2 つを連結)。
    pub fn next_u64(&mut self) -> u64 {
        let hi = self.next_u32() as u64;
        let lo = self.next_u32() as u64;
        (hi << 32) | lo
    }

    /// `[0, 1)` の一様乱数 (53 bit 精度)。
    pub fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / ((1u64 << 53) as f64)
    }

    /// `[0, len)` の整数インデックス。
    pub fn index(&mut self, len: usize) -> usize {
        if len == 0 {
            return 0;
        }
        (((self.next_u64() >> 32) * len as u64) >> 32) as usize
    }

    /// 標準正規乱数 (Box-Muller)。テスト支援・カバレッジ試験用。
    pub fn normal(&mut self) -> f64 {
        let u1 = 1.0 - self.uniform(); // (0, 1]
        let u2 = self.uniform();
        (-2.0 * u1.ln()).sqrt() * (std::f64::consts::PI * 2.0 * u2).cos()
    }
}

/// 片側検定 / 両側検定 (仕様 §3.5 の `tails`)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tails {
    /// `tails = 1`。
    One,
    /// `tails = 2`。
    Two,
}

impl Tails {
    /// p 値計算に使う乗数。
    pub fn multiplier(self) -> f64 {
        match self {
            Tails::One => 1.0,
            Tails::Two => 2.0,
        }
    }
}

/// パーセンタイル信頼区間 (仕様 §3.4)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConfidenceInterval {
    pub lower: f64,
    pub upper: f64,
}

impl ConfidenceInterval {
    pub fn new(lower: f64, upper: f64) -> Self {
        ConfidenceInterval { lower, upper }
    }

    /// 区間幅。
    pub fn width(&self) -> f64 {
        self.upper - self.lower
    }

    /// 点推定が区間内にあるか。
    pub fn contains(&self, point: f64) -> bool {
        point >= self.lower && point <= self.upper
    }
}

/// ブートストラップ分布。`values` は昇順に保つ。
#[derive(Clone, Debug)]
pub struct Distribution {
    values: Vec<f64>,
}

impl Distribution {
    /// 空または非有限値を含む分布は作れない (A11)。
    pub fn new(values: Vec<f64>) -> Result<Self> {
        if values.is_empty() {
            return Err(StatsError::Empty);
        }
        for (i, v) in values.iter().enumerate() {
            if !v.is_finite() {
                return Err(StatsError::NonFinite(i));
            }
        }
        let mut sorted = values;
        sorted.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        Ok(Distribution { values: sorted })
    }

    /// 非有限値を除外して構築する。仕様 §3.5 の「非有限値は除外する HACK」に対応。
    pub(crate) fn new_finite_only(values: Vec<f64>) -> Result<Self> {
        let kept: Vec<f64> = values.into_iter().filter(|v| v.is_finite()).collect();
        if kept.is_empty() {
            return Err(StatsError::Empty);
        }
        Self::new(kept)
    }

    /// リサンプル数。
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// 常に `false` (A11)。
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// 昇順ソート済みの分布値。
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    /// 分布の点推定 (percentile 50)。
    pub fn point_estimate(&self) -> Result<f64> {
        percentile_sorted(&self.values, 50.0)
    }

    /// 基本 (percentile) ブートストラップ信頼区間 (仕様 §3.4)。
    ///
    /// `lb = P(50*(1-cl))`, `ub = P(50*(1+cl))`。
    pub fn confidence_interval(&self, cl: f64) -> Result<ConfidenceInterval> {
        if !cl.is_finite() || cl <= 0.0 || cl >= 1.0 {
            return Err(StatsError::InvalidConfidenceLevel(cl));
        }
        let lower = percentile_sorted(&self.values, 50.0 * (1.0 - cl))?;
        let upper = percentile_sorted(&self.values, 50.0 * (1.0 + cl))?;
        Ok(ConfidenceInterval::new(lower, upper))
    }

    /// 標準誤差 = ブートストラップ分布自体の**不偏**標準偏差 (仕様 §3.4)。
    pub fn standard_error(&self) -> Result<f64> {
        crate::stats::std_dev(&self.values)
    }

    /// p 値 (仕様 §3.5)。
    ///
    /// ```text
    /// hits = |{x in distribution : x < t}|
    /// p = min(hits, n - hits) / n * tails
    /// ```
    pub fn p_value(&self, t: f64, tails: Tails) -> Result<f64> {
        if !t.is_finite() {
            return Err(StatsError::Degenerate("t statistic is not finite"));
        }
        let n = self.values.len();
        let hits = self.values.iter().filter(|&&x| x < t).count();
        let smaller = hits.min(n - hits);
        Ok(smaller as f64 / n as f64 * tails.multiplier())
    }
}

/// `data` から同サイズを復元抽出して返す (仕様 §3.4)。
fn resample(data: &[f64], rng: &mut PcgRng) -> Vec<f64> {
    data.iter().map(|_| data[rng.index(data.len())]).collect()
}

/// 1 変量ブートストラップ。`statistic` を各リサンプルに適用して分布を作る (仕様 §3.4)。
pub fn bootstrap<F>(sample: &Sample, nresamples: usize, seed: u64, statistic: F) -> Result<Distribution>
where
    F: Fn(&Sample) -> f64,
{
    if nresamples == 0 {
        return Err(StatsError::Empty);
    }
    let mut rng = PcgRng::new(seed);
    let data = sample.as_slice().to_vec();
    let mut values: Vec<f64> = Vec::with_capacity(nresamples);
    for _ in 0..nresamples {
        let resampled = Sample::from_validated(resample(&data, &mut rng));
        values.push(statistic(&resampled));
    }
    Distribution::new(values)
}

/// mixed ブートストラップ: 2 サンプルをプールして `n_a + n_b` サイズで復元抽出し、
/// 先頭 `n_a` を a・残りを b として Welch の t を計算する (仕様 §3.5)。
///
/// 非有限値の統計量は除外される。
pub fn mixed_bootstrap_t(a: &Sample, b: &Sample, nresamples: usize, seed: u64) -> Result<Distribution> {
    if nresamples == 0 {
        return Err(StatsError::Empty);
    }
    let mut rng = PcgRng::new(seed);
    let pooled: Vec<f64> = a.as_slice().iter().chain(b.as_slice()).copied().collect();
    let na = a.len();
    let total = pooled.len();

    let mut values: Vec<f64> = Vec::with_capacity(nresamples);
    for _ in 0..nresamples {
        let mut drawn: Vec<f64> = Vec::with_capacity(total);
        for _ in 0..total {
            drawn.push(pooled[rng.index(total)]);
        }
        let ra = Sample::from_validated(drawn[..na].to_vec());
        let rb = Sample::from_validated(drawn[na..].to_vec());
        if let Ok(t) = welch_t(&ra, &rb) {
            values.push(t);
        }
    }
    Distribution::new_finite_only(values)
}

/// slope のブートストラップ分布 (仕様 §3.6: `Data::bootstrap(nresamples, |d| Slope::fit(d).0)`)。
///
/// `(x, y)` の対を同数復元抽出して原点通過 OLS の傾きを計算する。
pub fn bootstrap_slope(points: &[(f64, f64)], nresamples: usize, seed: u64) -> Result<Distribution> {
    if nresamples == 0 {
        return Err(StatsError::Empty);
    }
    if points.len() < 2 {
        return Err(StatsError::TooSmall(points.len()));
    }
    let mut rng = PcgRng::new(seed);
    let mut values: Vec<f64> = Vec::with_capacity(nresamples);
    for _ in 0..nresamples {
        let mut drawn: Vec<(f64, f64)> = Vec::with_capacity(points.len());
        for _ in 0..points.len() {
            drawn.push(points[rng.index(points.len())]);
        }
        values.push(fit_slope(&drawn)?.slope);
    }
    Distribution::new_finite_only(values)
}

/// 相対変化のための二変量ブートストラップ (仕様 §3.5)。
///
/// 仕様の記述どおり「**a のリサンプルは chunk ごとに 1 回、b は反復ごとに再抽出**」
/// という方式で、a を固定・b を変動させて分布を作る。`chunk_size` は a の
/// リサンプルを使い回す反復回数 (仕様には数値規定がないため非依存パラメータ。
/// 既定では 100)。
pub(crate) fn bivariate_bootstrap_ratio<FS, FT>(
    a: &Sample,
    b: &Sample,
    nresamples: usize,
    seed: u64,
    chunk_size: usize,
    stat_a: FS,
    stat_b: FT,
) -> Result<Distribution>
where
    FS: Fn(&Sample) -> f64,
    FT: Fn(&Sample) -> f64,
{
    if nresamples == 0 {
        return Err(StatsError::Empty);
    }
    let chunk_size = chunk_size.max(1);
    let mut rng_a = PcgRng::new(seed);
    let mut rng_b = PcgRng::new(seed ^ 0x5DEE_CE66_D000_0001);

    let a_data = a.as_slice().to_vec();
    let b_data = b.as_slice().to_vec();

    let mut values: Vec<f64> = Vec::with_capacity(nresamples);
    let mut done = 0usize;
    while done < nresamples {
        // chunk の先頭で a のリサンプルを 1 回だけ引き直す。
        let ra = Sample::from_validated(resample(&a_data, &mut rng_a));
        let sa = stat_a(&ra);

        let end = (done + chunk_size).min(nresamples);
        while done < end {
            let rb = Sample::from_validated(resample(&b_data, &mut rng_b));
            let sb = stat_b(&rb);
            values.push(sa / sb - 1.0);
            done += 1;
        }
    }
    Distribution::new_finite_only(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_is_deterministic_and_in_range() {
        let mut a = PcgRng::new(42);
        let mut b = PcgRng::new(42);
        for _ in 0..128 {
            assert_eq!(a.next_u32(), b.next_u32());
        }
        let mut r = PcgRng::new(7);
        for _ in 0..1000 {
            let u = r.uniform();
            assert!(u >= 0.0 && u < 1.0);
            assert!(r.index(10) < 10);
            assert!(r.normal().is_finite());
        }
    }

    #[test]
    fn resample_preserves_size_and_domain() {
        let s = Sample::new(vec![1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();
        let mut rng = PcgRng::new(1);
        for _ in 0..50 {
            let r = resample(s.as_slice(), &mut rng);
            assert_eq!(r.len(), s.len());
            assert!(r.iter().all(|v| s.as_slice().contains(v)));
        }
    }
}
