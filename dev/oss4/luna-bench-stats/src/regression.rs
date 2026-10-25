//! 線形回帰: 原点通過 OLS の slope と**修正版 r²**。
//!
//! 仕様: `projects/software/oss4/reports/07-criterion-analysis.md` §3.6
//!
//! - slope: 原点を通る直線 `y = m*x` の OLS
//!   ```text
//!   m = Σ(x_i * y_i) / Σ(x_i * x_i)        // dot(x,y) / dot(x,x)
//!   ```
//! - r² (決定係数):
//!   ```text
//!   y_bar  = Σy / n
//!   ss_res = Σ(y_i - m*x_i)²
//!   ss_tot = Σ(y_i - y_bar)²               // ← 修正版
//!   r²     = 1 - ss_res / ss_tot
//!   ```
//!
//! ## 上流のバグと本実装の扱い
//!
//! 仕様レポート §3.6 に記録されたとおり、criterion 0.7.0 では `ss_tot` の累積式が
//! ```text
//! ss_tot = ss_res + (y - y_bar).powi(2);    // BUG: ss_tot ではなく ss_res を参照
//! ```
//!   となっており、報告 R² が `1 - ss_res / (ss_res_final + (y_last - y_bar)²)` に崩れる。
//! 例: `x=[1,2,3,4], y=[1.1,1.9,3.2,3.8]` で slope=0.99 のとき、正しい r² は `0.978444`
//! だが上流は `0.945719` を報告する。
//!
//! 本クレートは**修正版を正**として実装する。バグ再現用の API は提供しない。
//!
//! クリーンルーム実装: 上記レポートに書かれた定義のみを使用した (ソース非参照)。

use crate::stats::StatsError;
use crate::Result;

/// 原点通過 OLS のフィット結果 (仕様 §3.6)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlopeFit {
    /// 傾き `m = Σxy / Σx²`。
    pub slope: f64,
    /// **修正版**決定係数 `1 - ss_res/ss_tot`。
    pub r_squared: f64,
    /// `Σ(x_i*y_i)`。
    pub s_xy: f64,
    /// `Σ(x_i*x_i)`。
    pub s_xx: f64,
    /// `Σ(y_i - m*x_i)²`。
    pub ss_res: f64,
    /// `Σ(y_i - y_bar)²`。
    pub ss_tot: f64,
}

/// 入力検証。有限値かつ 2 点以上を要求する。
fn validate_points(points: &[(f64, f64)]) -> Result<()> {
    for (i, &(x, y)) in points.iter().enumerate() {
        if !x.is_finite() || !y.is_finite() {
            return Err(StatsError::NonFinite(i));
        }
    }
    if points.is_empty() {
        return Err(StatsError::Empty);
    }
    if points.len() < 2 {
        return Err(StatsError::TooSmall(points.len()));
    }
    Ok(())
}

/// 原点を通る直線 `y = m*x` の OLS フィット (仕様 §3.6)。
pub fn fit_slope(points: &[(f64, f64)]) -> Result<SlopeFit> {
    validate_points(points)?;

    let mut s_xy = 0.0f64;
    let mut s_xx = 0.0f64;
    for &(x, y) in points {
        s_xy += x * y;
        s_xx += x * x;
    }
    if s_xx == 0.0 {
        return Err(StatsError::Degenerate("sum of squares of x is zero"));
    }
    let slope = s_xy / s_xx;

    let y_bar: f64 = points.iter().map(|&(_, y)| y).sum::<f64>() / points.len() as f64;

    let mut ss_res = 0.0f64;
    let mut ss_tot = 0.0f64;
    for &(x, y) in points {
        let residual = y - slope * x;
        ss_res += residual * residual; // 修正版: 正しく ss_res に累積
        let dev = y - y_bar;
        ss_tot += dev * dev; // 修正版: ss_tot に累積 (上流バグはここで ss_res を参照)
    }

    if ss_tot == 0.0 {
        return Err(StatsError::Degenerate(
            "total sum of squares is zero; r^2 undefined",
        ));
    }
    Ok(SlopeFit {
        slope,
        r_squared: 1.0 - ss_res / ss_tot,
        s_xy,
        s_xx,
        ss_res,
        ss_tot,
    })
}

/// slope のみを返す便利関数。
pub fn slope(points: &[(f64, f64)]) -> Result<f64> {
    Ok(fit_slope(points)?.slope)
}

/// **修正版** r² のみを返す便利関数。
pub fn r_squared(points: &[(f64, f64)]) -> Result<f64> {
    Ok(fit_slope(points)?.r_squared)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_vectors() {
        let pts = [(1.0, 1.1), (2.0, 1.9), (3.0, 3.2), (4.0, 3.8)];
        let f = fit_slope(&pts).unwrap();
        // 29.7 / 30 = 0.99 (浮動小数点的には 0.9900000000000001)
        assert!((f.slope - 0.99).abs() <= 1e-12);
        assert!((f.r_squared - 0.978_444_444_444_444_5).abs() < 1e-9);

        let perfect = [(1.0, 2.0), (2.0, 4.0), (3.0, 6.0), (4.0, 8.0)];
        assert_eq!(fit_slope(&perfect).unwrap().slope, 2.0);
        assert_eq!(fit_slope(&perfect).unwrap().r_squared, 1.0);
    }
}
