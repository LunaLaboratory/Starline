//! 受入条件 A9 (slope) / A10 (修正版 r²)。
//!
//! 既知ベクトル:
//! - `x=[1,2,3,4], y=[2,4,6,8]` -> slope = 2.0
//! - `x=[1,2,3,4], y=[1.1,1.9,3.2,3.8]` -> slope = 0.99, 正しい r² = 0.978444
//!   (criterion 0.7.0 は 0.945719 と誤答する)

use luna_bench_stats::regression::{fit_slope, r_squared, slope};
use luna_bench_stats::stats::StatsError;

const KNOWN: [(f64, f64); 4] = [(1.0, 1.1), (2.0, 1.9), (3.0, 3.2), (4.0, 3.8)];
const PERFECT: [(f64, f64); 4] = [(1.0, 2.0), (2.0, 4.0), (3.0, 6.0), (4.0, 8.0)];

#[test]
fn a9_slope_known_vector() {
    assert_eq!(slope(&PERFECT).unwrap(), 2.0);
    let f = fit_slope(&PERFECT).unwrap();
    assert_eq!(f.slope, 2.0);
}

#[test]
fn a9_slope_known_vector_two() {
    // x=[1,2,3,4], y=[1.1,1.9,3.2,3.8] -> slope = 0.99 (Σxy/Σx² = 29.7/30)
    let f = fit_slope(&KNOWN).unwrap();
    assert!((f.slope - 0.99).abs() <= 1e-12);
    assert!((f.s_xy - 29.7).abs() <= 1e-12);
    assert_eq!(f.s_xx, 30.0);
}

#[test]
fn a9_slope_intermediate_quantities() {
    let f = fit_slope(&PERFECT).unwrap();
    // s_xy = 1*2 + 2*4 + 3*6 + 4*8 = 2+8+18+32 = 60
    assert_eq!(f.s_xy, 60.0);
    // s_xx = 1 + 4 + 9 + 16 = 30
    assert_eq!(f.s_xx, 30.0);
    assert_eq!(f.slope, 2.0);
}

#[test]
fn a9_slope_through_origin_only() {
    // y = 3x + 5 (原点を通らない) でも原点通過 OLS なので傾きは 1430/385 = 3.7142857...
    let pts: Vec<(f64, f64)> = (1..=10).map(|i| (i as f64, 3.0 * i as f64 + 5.0)).collect();
    let f = fit_slope(&pts).unwrap();
    let manual: f64 = pts.iter().map(|&(x, y)| x * y).sum();
    let man2: f64 = pts.iter().map(|&(x, _)| x * x).sum();
    assert_eq!(manual, 1430.0);
    assert_eq!(man2, 385.0);
    assert!((f.slope - manual / man2).abs() <= 1e-15 * (manual / man2).abs());
    assert!((f.slope - 1430.0 / 385.0).abs() < 1e-12);
}

#[test]
fn a9_slope_perfect_fit_has_zero_residuals() {
    let f = fit_slope(&PERFECT).unwrap();
    assert_eq!(f.ss_res, 0.0);
    assert!(f.ss_tot > 0.0);
}

#[test]
fn a9_slope_rejects_zero_xx() {
    let pts = [(0.0, 1.0), (0.0, 2.0), (0.0, 3.0)];
    assert!(matches!(
        fit_slope(&pts).unwrap_err(),
        StatsError::Degenerate(_)
    ));
}

#[test]
fn a9_slope_rejects_bad_inputs() {
    assert_eq!(fit_slope(&[]).unwrap_err(), StatsError::Empty);
    assert_eq!(
        fit_slope(&[(1.0, 1.0)]).unwrap_err(),
        StatsError::TooSmall(1)
    );
    assert!(matches!(
        fit_slope(&[(1.0, f64::NAN)]).unwrap_err(),
        StatsError::NonFinite(0)
    ));
    assert!(matches!(
        fit_slope(&[(f64::NAN, 1.0), (1.0, 1.0)]).unwrap_err(),
        StatsError::NonFinite(0)
    ));
    assert!(matches!(
        fit_slope(&[(1.0, 1.0), (1.0, f64::INFINITY)]).unwrap_err(),
        StatsError::NonFinite(1)
    ));
}

// ---------------------------------------------------------------------------
// A10: 修正版 r²
// ---------------------------------------------------------------------------

#[test]
fn a10_corrected_r_squared_known_vector() {
    let f = fit_slope(&KNOWN).unwrap();
    assert!((f.slope - 0.99).abs() <= 1e-12);
    // 正しい r² = 0.978444...
    assert!((f.r_squared - 0.978_444_444_444_444_5).abs() < 1e-12);

    // 中間量の手計算
    // ss_res = 0.0121 + 0.0064 + 0.0529 + 0.0256 = 0.097
    // ss_tot = 1.96 + 0.36 + 0.49 + 1.69 = 4.5
    assert!((f.ss_res - 0.097).abs() <= 1e-12);
    assert!((f.ss_tot - 4.5).abs() <= 1e-12);
    assert!((f.r_squared - (1.0 - 0.097 / 4.5)).abs() < 1e-12);
}

#[test]
fn a10_perfect_fit_gives_r_squared_one() {
    let f = fit_slope(&PERFECT).unwrap();
    assert_eq!(f.r_squared, 1.0);
    // 完全フィットなので ss_res = 0。上流バグでは除算ゼロになる危険があった場合。
    assert_eq!(f.ss_res, 0.0);
    assert_eq!(r_squared(&PERFECT).unwrap(), 1.0);
}

#[test]
fn a10_does_not_reproduce_upstream_buggy_value() {
    // criterion 0.7.0 は 0.945719 を報告する。本実装は 0.978444 を返す。
    let f = fit_slope(&KNOWN).unwrap();
    let buggy = 0.945_719_f64;
    assert!(
        (f.r_squared - buggy).abs() > 1e-6,
        "r2 = {} matches the buggy upstream value",
        f.r_squared
    );
    assert!(f.r_squared > buggy);
}

#[test]
fn a10_ss_tot_uses_y_mean_not_ss_res() {
    // 上流バグ: ss_tot = ss_res + Σ(y - y_bar)² の最終 iterative 形。
    // y_bar = 2.5, y_last = 3.8 -> buggy ss_tot = 0.097 + (3.8-2.5)² = 0.097 + 1.69 = 1.787
    // 修正版 ss_tot = 1.96 + 0.36 + 0.49 + 1.69 = 4.5
    let f = fit_slope(&KNOWN).unwrap();
    let y_bar = KNOWN.iter().map(|&(_, y)| y).sum::<f64>() / KNOWN.len() as f64;
    assert_eq!(y_bar, 2.5);
    let buggy_ss_tot = f.ss_res + (KNOWN[KNOWN.len() - 1].1 - y_bar).powi(2);
    assert!((f.ss_tot - buggy_ss_tot).abs() > 1.0);
    assert_eq!(f.ss_tot, 4.5);
}

#[test]
fn a10_flat_data_gives_undefined_r_squared() {
    // 全ての y が同値なら ss_tot = 0 で r² は定義できない。
    let pts = [(1.0, 5.0), (2.0, 5.0), (3.0, 5.0)];
    assert!(matches!(
        fit_slope(&pts).unwrap_err(),
        StatsError::Degenerate(_)
    ));
}

#[test]
fn a10_r_squared_may_be_negative_for_poor_fit() {
    // 原点通過直線より悪い場合、r² は負になる (数学的に正しい)。
    let pts = [(1.0, -1.0), (2.0, -2.0), (3.0, -3.0), (4.0, 100.0)];
    let f = fit_slope(&pts).unwrap();
    assert!(f.r_squared.is_finite());
    // 貧拟合致なので 1 未満
    assert!(f.r_squared < 1.0);
}

#[test]
fn a10_scaling_invariance() {
    // x と y を定数倍しても slope と r² は (数値誤差の範囲で) 変わらないはず。
    let pts: Vec<(f64, f64)> = KNOWN.to_vec();
    let f1 = fit_slope(&pts).unwrap();
    let scaled: Vec<(f64, f64)> = pts.iter().map(|&(x, y)| (x * 10.0, y * 10.0)).collect();
    let f2 = fit_slope(&scaled).unwrap();
    assert!((f1.slope - f2.slope).abs() <= 1e-12);
    assert!((f1.r_squared - f2.r_squared).abs() <= 1e-12);
}
