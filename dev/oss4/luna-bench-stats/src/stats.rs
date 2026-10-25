//! 1 変量記述統計。
//!
//! 仕様: `projects/software/oss4/reports/07-criterion-analysis.md`
//! - SS3.1 平均 / 不偏分散 / 標準偏差 / MAD (1.4826 倍)
//! - SS3.2 percentile 線形補間 (type 7)
//! - SS3.3 Tukey 法 (mild/severe フェンス・5 分類)
//!
//! クリーンルーム実装: 上記レポートに書かれた定義のみを使用した。

use crate::Result;
use std::cmp::Ordering;
use std::error::Error as StdError;
use std::fmt;

/// MAD の正規母数 σ へのスケール定数 (仕様 SS3.1)。
pub const MAD_SCALE: f64 = 1.4826;

/// このクレートの全 fallible エントリポイントが返す統一エラー型。
#[derive(Debug, Clone, PartialEq)]
pub enum StatsError {
    /// 入力コレクションが空だった。
    Empty,
    /// 入力コレクションの要素数が 2 未満だった (要素数)。仕様 SS3.1 の
    /// 「要素数 2 以上」不変条件に対応。
    TooSmall(usize),
    /// `index` 番目の要素が NaN または無限値だった。
    NonFinite(usize),
    /// `[0, 100]` 外の percentile が要求された。
    InvalidPercentile(f64),
    /// 開区間 `(0, 1)` 外の信頼水準が要求された。
    InvalidConfidenceLevel(f64),
    /// 入力に対して数学的に定義されない量が要求された。
    Degenerate(&'static str),
}

impl fmt::Display for StatsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StatsError::Empty => write!(f, "sample is empty"),
            StatsError::TooSmall(n) => {
                write!(f, "sample has {} element(s); at least 2 are required", n)
            }
            StatsError::NonFinite(i) => {
                write!(f, "element at index {} is NaN or infinite", i)
            }
            StatsError::InvalidPercentile(p) => {
                write!(f, "percentile {} is outside [0, 100]", p)
            }
            StatsError::InvalidConfidenceLevel(cl) => {
                write!(f, "confidence level {} is outside (0, 1)", cl)
            }
            StatsError::Degenerate(what) => write!(f, "degenerate input: {}", what),
        }
    }
}

impl StdError for StatsError {}

/// 有限値検証。
fn validate(values: &[f64]) -> std::result::Result<(), StatsError> {
    for (i, v) in values.iter().enumerate() {
        if !v.is_finite() {
            return Err(StatsError::NonFinite(i));
        }
    }
    Ok(())
}

/// 昇順ソート (NaN フォールバック付き)。
fn sort_ascending(values: &[f64]) -> Vec<f64> {
    let mut sorted = values.to_vec();
    sorted.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    sorted
}

/// 昇順にソート済みのスライスに対する type 7 線形補間 percentile。
///
/// 仕様 SS3.2 の定義式:
/// ```text
/// len = L - 1
/// if p == 100: return v[len]
/// rank = (p / 100) * len
/// integer = floor(rank); fraction = rank - integer
/// return v[integer] + (v[integer+1] - v[integer]) * fraction
/// ```
///
/// Excel の `PERCENTILE.INC` と同型。ソート済みでないスライスを渡してはならない。
pub fn percentile_sorted(sorted: &[f64], p: f64) -> Result<f64> {
    if !p.is_finite() || p < 0.0 || p > 100.0 {
        return Err(StatsError::InvalidPercentile(p));
    }
    if sorted.is_empty() {
        return Err(StatsError::Empty);
    }
    let last = sorted.len() - 1;
    if p >= 100.0 {
        return Ok(sorted[last]);
    }
    let rank = (p / 100.0) * last as f64;
    let integer = rank.floor();
    let fraction = rank - integer;
    let i = (integer as usize).min(last - 1);
    Ok(sorted[i] + (sorted[i + 1] - sorted[i]) * fraction)
}

/// 共通入力検証: 有限値・非空・2 要素以上。
fn require(values: &[f64]) -> Result<()> {
    validate(values)?;
    if values.is_empty() {
        return Err(StatsError::Empty);
    }
    if values.len() < 2 {
        return Err(StatsError::TooSmall(values.len()));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// 生スライス向けフリー関数
// ---------------------------------------------------------------------------

/// 標本平均 `Σx_i / n` (仕様 SS3.1)。
pub fn mean(values: &[f64]) -> Result<f64> {
    require(values)?;
    Ok(values.iter().sum::<f64>() / values.len() as f64)
}

/// **不偏**分散 `Σ(x_i - mean)² / (n - 1)` (仕様 SS3.1)。二段階計算。
pub fn var(values: &[f64]) -> Result<f64> {
    require(values)?;
    let m = mean(values)?;
    let ss = values.iter().map(|x| (x - m) * (x - m)).sum::<f64>();
    Ok(ss / (values.len() - 1) as f64)
}

/// 標準偏差 `sqrt(var)` (仕様 SS3.1)。
pub fn std_dev(values: &[f64]) -> Result<f64> {
    Ok(var(values)?.sqrt())
}

/// 中央値 = `percentile(50)` (仕様 SS3.1・SS3.2)。
pub fn median(values: &[f64]) -> Result<f64> {
    require(values)?;
    percentile_sorted(&sort_ascending(values), 50.0)
}

/// type 7 線形補間 percentile (仕様 SS3.2)。ソートは内部で行う。
pub fn percentile(values: &[f64], p: f64) -> Result<f64> {
    require(values)?;
    percentile_sorted(&sort_ascending(values), p)
}

/// `(q1, median, q3)` (仕様 SS3.2)。
pub fn quartiles(values: &[f64]) -> Result<(f64, f64, f64)> {
    require(values)?;
    let sorted = sort_ascending(values);
    Ok((
        percentile_sorted(&sorted, 25.0)?,
        percentile_sorted(&sorted, 50.0)?,
        percentile_sorted(&sorted, 75.0)?,
    ))
}

/// MAD = `1.4826 × median(|x_i - median|)` (仕様 SS3.1)。
pub fn mad(values: &[f64]) -> Result<f64> {
    require(values)?;
    let med = median(values)?;
    let mut abs: Vec<f64> = values.iter().map(|x| (x - med).abs()).collect();
    abs.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    Ok(MAD_SCALE * percentile_sorted(&abs, 50.0)?)
}

// ---------------------------------------------------------------------------
// Sample
// ---------------------------------------------------------------------------

/// 有限値かつ要素数 2 以上のことを保証した 1 変量サンプル。
#[derive(Clone, Debug)]
pub struct Sample {
    data: Vec<f64>,
    sorted: Vec<f64>,
}

impl Sample {
    /// 検証付きコンストラクタ。NaN / 無限 / 空 / 単一値は `Err` (受入条件 A11)。
    pub fn new<I>(values: I) -> Result<Self>
    where
        I: IntoIterator<Item = f64>,
    {
        let data: Vec<f64> = values.into_iter().collect();
        require(&data)?;
        Ok(Self::from_validated(data))
    }

    /// 事前検証済みデータから構築する内部 fast path (ブートストラップ用)。
    pub(crate) fn from_validated(data: Vec<f64>) -> Self {
        let sorted = sort_ascending(&data);
        Sample { data, sorted }
    }

    /// 要素数。
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// `Sample` は 2 要素以上を保証するため常に `false`。
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// 元の順序の値を返す (Tukey 分類結果と 1:1 で対応)。
    pub fn as_slice(&self) -> &[f64] {
        &self.data
    }

    /// 昇順ソート済みの値を返す。
    pub fn as_sorted_slice(&self) -> &[f64] {
        &self.sorted
    }

    /// 元の順序で反復する。
    pub fn iter(&self) -> std::slice::Iter<'_, f64> {
        self.data.iter()
    }

    /// 最小値。
    pub fn min(&self) -> f64 {
        self.sorted[0]
    }

    /// 最大値。
    pub fn max(&self) -> f64 {
        self.sorted[self.sorted.len() - 1]
    }

    /// 標本平均 `Σx_i / n` (仕様 SS3.1)。
    pub fn mean(&self) -> Result<f64> {
        Ok(self.data.iter().sum::<f64>() / self.data.len() as f64)
    }

    /// **不偏**分散 `Σ(x_i - mean)² / (n - 1)` (仕様 SS3.1)。
    pub fn variance(&self) -> Result<f64> {
        let m = self.mean()?;
        let ss = self.data.iter().map(|x| (x - m) * (x - m)).sum::<f64>();
        Ok(ss / (self.data.len() - 1) as f64)
    }

    /// 標準偏差 (仕様 SS3.1)。
    pub fn std_dev(&self) -> Result<f64> {
        Ok(self.variance()?.sqrt())
    }

    /// SD% = `std_dev / mean × 100` (仕様 SS3.1)。
    pub fn std_dev_percent(&self) -> Result<f64> {
        let m = self.mean()?;
        if m == 0.0 {
            return Err(StatsError::Degenerate("mean is zero"));
        }
        Ok(self.std_dev()? / m * 100.0)
    }

    /// 中央値 = `percentile(50)` (仕様 SS3.1)。
    pub fn median(&self) -> Result<f64> {
        percentile_sorted(&self.sorted, 50.0)
    }

    /// type 7 線形補間 percentile (仕様 SS3.2)。
    pub fn percentile(&self, p: f64) -> Result<f64> {
        percentile_sorted(&self.sorted, p)
    }

    /// `(q1, median, q3)` (仕様 SS3.2)。
    pub fn quartiles(&self) -> Result<(f64, f64, f64)> {
        Ok((
            percentile_sorted(&self.sorted, 25.0)?,
            percentile_sorted(&self.sorted, 50.0)?,
            percentile_sorted(&self.sorted, 75.0)?,
        ))
    }

    /// MAD = `1.4826 × median(|x_i - median|)` (仕様 SS3.1)。
    pub fn mad(&self) -> Result<f64> {
        let med = self.median()?;
        let mut abs: Vec<f64> = self.data.iter().map(|x| (x - med).abs()).collect();
        abs.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
        Ok(MAD_SCALE * percentile_sorted(&abs, 50.0)?)
    }

    /// MAD% = `mad / median × 100` (仕様 SS3.1)。
    pub fn mad_percent(&self) -> Result<f64> {
        let med = self.median()?;
        if med == 0.0 {
            return Err(StatsError::Degenerate("median is zero"));
        }
        Ok(self.mad()? / med * 100.0)
    }
}

impl<'a> IntoIterator for &'a Sample {
    type Item = &'a f64;
    type IntoIter = std::slice::Iter<'a, f64>;
    fn into_iter(self) -> Self::IntoIter {
        self.data.iter()
    }
}

impl From<Sample> for Vec<f64> {
    fn from(s: Sample) -> Vec<f64> {
        s.data
    }
}

// ---------------------------------------------------------------------------
// Tukey
// ---------------------------------------------------------------------------

/// Tukey フェンス (仕様 SS3.3)。
///
/// ```text
/// iqr = q3 - q1
/// severe_low  = q1 - 3*iqr
/// mild_low    = q1 - 1.5*iqr
/// mild_high   = q3 + 1.5*iqr
/// severe_high = q3 + 3*iqr
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TukeyFences {
    pub q1: f64,
    pub median: f64,
    pub q3: f64,
    pub iqr: f64,
    pub severe_low: f64,
    pub mild_low: f64,
    pub mild_high: f64,
    pub severe_high: f64,
}

impl TukeyFences {
    /// 値がどの区分に落ちるかを返す (仕様 SS3.3)。
    pub fn label_of(&self, x: f64) -> OutlierLabel {
        if x < self.severe_low {
            OutlierLabel::LowSevere
        } else if x < self.mild_low {
            OutlierLabel::LowMild
        } else if x <= self.mild_high {
            OutlierLabel::NotAnOutlier
        } else if x <= self.severe_high {
            OutlierLabel::HighMild
        } else {
            OutlierLabel::HighSevere
        }
    }
}

/// 外れ値ラベル 5 値 (仕様 SS3.3)。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OutlierLabel {
    LowSevere,
    LowMild,
    NotAnOutlier,
    HighMild,
    HighSevere,
}

impl OutlierLabel {
    pub fn as_str(self) -> &'static str {
        match self {
            OutlierLabel::LowSevere => "LowSevere",
            OutlierLabel::LowMild => "LowMild",
            OutlierLabel::NotAnOutlier => "NotAnOutlier",
            OutlierLabel::HighMild => "HighMild",
            OutlierLabel::HighSevere => "HighSevere",
        }
    }

    /// 外れ値 (mild 以上) かどうか。
    pub fn is_outlier(self) -> bool {
        !matches!(self, OutlierLabel::NotAnOutlier)
    }
}

impl fmt::Display for OutlierLabel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Sample {
    /// Tukey フェンスの 4 境界を計算する (仕様 SS3.3)。
    pub fn fences(&self) -> Result<TukeyFences> {
        let (q1, med, q3) = self.quartiles()?;
        let iqr = q3 - q1;
        Ok(TukeyFences {
            q1,
            median: med,
            q3,
            iqr,
            severe_low: q1 - 3.0 * iqr,
            mild_low: q1 - 1.5 * iqr,
            mild_high: q3 + 1.5 * iqr,
            severe_high: q3 + 3.0 * iqr,
        })
    }

    /// 元の順序で各要素の 5 分類ラベルを返す (仕様 SS3.3)。
    pub fn classify(&self) -> Result<Vec<OutlierLabel>> {
        let f = self.fences()?;
        Ok(self.data.iter().map(|&x| f.label_of(x)).collect())
    }

    /// `NotAnOutlier` の要素数 (仕様 SS3.3 の count 相当)。
    pub fn non_outlier_count(&self) -> Result<usize> {
        Ok(self
            .classify()?
            .iter()
            .filter(|l| !l.is_outlier())
            .count())
    }
}

/// 任意のスライスを Tukey 分類する便利関数 (仕様 SS3.3)。
pub fn classify_outliers(values: &[f64]) -> Result<Vec<OutlierLabel>> {
    Sample::new(values.iter().copied())?.classify()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_functions_match_spec_vectors() {
        let v = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(mean(&v).unwrap(), 2.5);
        assert!((var(&v).unwrap() - 5.0 / 3.0).abs() < 1e-12);
        assert!((std_dev(&v).unwrap() - (5.0f64 / 3.0).sqrt()).abs() < 1e-12);
        assert_eq!(median(&v).unwrap(), 2.5);
        assert_eq!(mad(&v).unwrap(), MAD_SCALE * 1.0);
        let q = quartiles(&v).unwrap();
        assert_eq!(q, (1.75, 2.5, 3.25));
    }

    #[test]
    fn rejects_bad_inputs() {
        assert_eq!(mean(&[]).unwrap_err(), StatsError::Empty);
        assert_eq!(mean(&[1.0]).unwrap_err(), StatsError::TooSmall(1));
        assert!(matches!(
            mean(&[1.0, f64::NAN]).unwrap_err(),
            StatsError::NonFinite(1)
        ));
        assert!(matches!(
            mean(&[1.0, f64::INFINITY]).unwrap_err(),
            StatsError::NonFinite(1)
        ));
    }
}
