//! 受入条件 A1 (percentile 線形補間) / A2 (平均・不変分散) / A3 (MAD) / A11 (NaN・有限値)。

use luna_bench_stats::stats::{
    classify_outliers, mad, mean, median, percentile, quartiles, std_dev, var, OutlierLabel,
    Sample, StatsError, MAD_SCALE,
};

/// 相対誤差が `tol` 以下であることを確認する。
fn rel_close(actual: f64, expected: f64, tol: f64) {
    let denom = expected.abs().max(f64::MIN_POSITIVE);
    assert!(
        (actual - expected).abs() / denom <= tol,
        "actual={} expected={}",
        actual,
        expected
    );
}

// ---------------------------------------------------------------------------
// A1: percentile 線形補間 (type 7)
// ---------------------------------------------------------------------------

#[test]
fn a1_percentile_linear_interpolation_known_vector() {
    let v = [1.0, 2.0, 3.0, 4.0];
    rel_close(percentile(&v, 25.0).unwrap(), 1.75, 1e-12);
    rel_close(percentile(&v, 50.0).unwrap(), 2.5, 1e-12);
    rel_close(percentile(&v, 75.0).unwrap(), 3.25, 1e-12);
}

#[test]
fn a1_percentile_boundary_p0_and_p100() {
    let v = [1.0, 2.0, 3.0, 4.0];
    // p = 0 -> rank 0 -> v[0]
    rel_close(percentile(&v, 0.0).unwrap(), 1.0, 1e-12);
    // p = 100 -> v[len]
    rel_close(percentile(&v, 100.0).unwrap(), 4.0, 1e-12);
}

#[test]
fn a1_percentile_unsorted_input_is_sorted_internally() {
    let v = [4.0, 1.0, 3.0, 2.0];
    rel_close(percentile(&v, 50.0).unwrap(), 2.5, 1e-12);
    let s = Sample::new(vec![9.0, 1.0, 5.0]).unwrap();
    rel_close(s.percentile(50.0).unwrap(), 5.0, 1e-12);
}

#[test]
fn a1_percentile_deciles_ten_points() {
    let v: Vec<f64> = (1..=10).map(f64::from).collect();
    // L = 10, len = 9
    rel_close(percentile(&v, 10.0).unwrap(), 1.9, 1e-12);
    rel_close(percentile(&v, 50.0).unwrap(), 5.5, 1e-12);
    rel_close(percentile(&v, 90.0).unwrap(), 9.1, 1e-12);
}

#[test]
fn a1_percentile_median_matches_even_odd_lengths() {
    assert_eq!(median(&[1.0, 2.0, 3.0]).unwrap(), 2.0);
    assert_eq!(median(&[1.0, 2.0, 3.0, 4.0]).unwrap(), 2.5);
    // 重複値
    assert_eq!(median(&[1.0, 1.0, 1.0]).unwrap(), 1.0);
}

#[test]
fn a1_quartiles_are_ordered() {
    let v = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
    let (q1, q2, q3) = quartiles(&v).unwrap();
    assert!(q1 <= q2 && q2 <= q3);
    assert_eq!(q1, 2.5);
    assert_eq!(q2, 4.0);
    assert_eq!(q3, 5.5);
    assert!(matches!(quartiles(&[1.0]).unwrap_err(), StatsError::TooSmall(1)));
}

#[test]
fn a1_percentile_rejects_out_of_range_p() {
    let v = [1.0, 2.0, 3.0, 4.0];
    assert!(matches!(
        percentile(&v, -0.1).unwrap_err(),
        StatsError::InvalidPercentile(_)
    ));
    assert!(matches!(
        percentile(&v, 100.1).unwrap_err(),
        StatsError::InvalidPercentile(_)
    ));
    assert!(matches!(
        percentile(&v, f64::NAN).unwrap_err(),
        StatsError::InvalidPercentile(_)
    ));
}

// ---------------------------------------------------------------------------
// A2: 平均 / 不偏分散 / 標準偏差
// ---------------------------------------------------------------------------

#[test]
fn a2_mean_variance_std_dev() {
    let v = [1.0, 2.0, 3.0, 4.0];
    rel_close(mean(&v).unwrap(), 2.5, 1e-12);
    rel_close(var(&v).unwrap(), 5.0 / 3.0, 1e-12);
    rel_close(std_dev(&v).unwrap(), (5.0f64 / 3.0).sqrt(), 1e-12);
}

#[test]
fn a2_variance_is_unbiased_not_population() {
    let v = [1.0, 2.0, 3.0, 4.0];
    // 母分散 (n 割り) は 1.25。不偏分散 (n-1 割り) は 5/3。
    let population = 1.25;
    let unbiased = 5.0 / 3.0;
    rel_close(var(&v).unwrap(), unbiased, 1e-12);
    assert!((var(&v).unwrap() - population).abs() > 1e-6);
}

#[test]
fn a2_sample_agrees_with_free_functions() {
    let raw = [3.0, 1.0, 4.0, 1.0, 5.0, 9.0, 2.0, 6.0];
    let s = Sample::new(raw.to_vec()).unwrap();
    rel_close(s.mean().unwrap(), mean(&raw).unwrap(), 1e-15);
    rel_close(s.variance().unwrap(), var(&raw).unwrap(), 1e-15);
    rel_close(s.std_dev().unwrap(), std_dev(&raw).unwrap(), 1e-15);
    rel_close(s.median().unwrap(), median(&raw).unwrap(), 1e-15);
}

#[test]
fn a2_std_dev_percent_and_mad_percent() {
    let v = [10.0, 20.0, 30.0, 40.0];
    let s = Sample::new(v.to_vec()).unwrap();
    // mean = median = 25, std_dev = sqrt(500/3) = 12.909944487358092
    // SD% = 12.909944487358092 / 25 * 100 = 51.63977794943222
    assert!((s.std_dev_percent().unwrap() - 51.63977794943222).abs() < 1e-9);
    // |x - 25| = [15, 5, 5, 15] -> median = 10 -> MAD = 14.826
    // MAD% = 14.826 / 25 * 100 = 59.304
    assert!((s.mad_percent().unwrap() - 59.304).abs() < 1e-9);
}

#[test]
fn a2_percentage_helpers_reject_zero_denominator() {
    // mean = 0 -> SD% は undefined
    let s = Sample::new(vec![-2.0, 0.0, 2.0]).unwrap();
    assert!(matches!(
        s.std_dev_percent().unwrap_err(),
        StatsError::Degenerate(_)
    ));
    // median = 0 -> MAD% は undefined
    let t = Sample::new(vec![-1.0, 0.0, 1.0]).unwrap();
    assert!(matches!(
        t.mad_percent().unwrap_err(),
        StatsError::Degenerate(_)
    ));
}

#[test]
fn a2_variance_of_constant_sample_is_zero() {
    let s = Sample::new(vec![7.0, 7.0, 7.0, 7.0]).unwrap();
    assert_eq!(s.variance().unwrap(), 0.0);
    assert_eq!(s.std_dev().unwrap(), 0.0);
}

// ---------------------------------------------------------------------------
// A3: MAD (1.4826 倍)
// ---------------------------------------------------------------------------

#[test]
fn a3_mad_known_vector() {
    let v = [1.0, 2.0, 3.0, 4.0];
    // median = 2.5, |x - 2.5| = [1.5, 0.5, 0.5, 1.5] -> median = 1.0
    rel_close(mad(&v).unwrap(), 1.4826, 1e-12);
}

#[test]
fn a3_mad_uses_multiplier_constant() {
    let v = [2.0, 4.0, 6.0, 100.0];
    let med = median(&v).unwrap();
    let mut devs: Vec<f64> = v.iter().map(|x| (x - med).abs()).collect();
    devs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    rel_close(mad(&v).unwrap(), MAD_SCALE * median(&devs).unwrap(), 1e-12);
    assert_eq!(MAD_SCALE, 1.4826);
}

#[test]
fn a3_mad_is_robust_to_outlier() {
    let base = [1.0, 2.0, 3.0, 4.0, 5.0];
    // base  : median 3, 偏差 [2,1,0,1,2] -> median 1.0 -> MAD = 1.4826
    // outlr : median 3.5, 偏差 [2.5,1.5,0.5,0.5,1.5,96.5] -> ソート [0.5,0.5,1.5,1.5,2.5,96.5]
    //         の median = 1.5 -> MAD = 1.4826*1.5 = 2.2239
    let with_outlier = [1.0, 2.0, 3.0, 4.0, 5.0, 100.0];
    let sd_base = std_dev(&base).unwrap();
    let mad_base = mad(&base).unwrap();
    let sd_out = std_dev(&with_outlier).unwrap();
    let mad_out = mad(&with_outlier).unwrap();
    // SD は外れ値で約 25 倍に増える
    assert!(
        sd_out / sd_base > 10.0,
        "sd ratio = {}",
        sd_out / sd_base
    );
    // MAD は 1.5 倍にとどまる
    assert!((mad_base - MAD_SCALE).abs() < 1e-12);
    assert!((mad_out - MAD_SCALE * 1.5).abs() <= 1e-12);
    assert!((mad_out / mad_base - 1.5).abs() <= 1e-12);
}

// ---------------------------------------------------------------------------
// A11: NaN / 有限値 — panic も無言伝播もしない
// ---------------------------------------------------------------------------

#[test]
fn a11_nan_and_infinite_are_rejected() {
    let bad_inputs: Vec<(&str, Vec<f64>)> = vec![
        ("nan", vec![1.0, f64::NAN]),
        ("nan-first", vec![f64::NAN, 1.0]),
        ("nan-middle", vec![1.0, f64::NAN, 2.0]),
        ("pos-inf", vec![1.0, f64::INFINITY]),
        ("neg-inf", vec![1.0, f64::NEG_INFINITY]),
        ("all-nan", vec![f64::NAN, f64::NAN]),
    ];
    for (name, input) in bad_inputs {
        assert!(
            matches!(mean(&input).unwrap_err(), StatsError::NonFinite(_)),
            "free fn must reject {}",
            name
        );
        assert!(
            matches!(var(&input).unwrap_err(), StatsError::NonFinite(_)),
            "var must reject {}",
            name
        );
        assert!(
            matches!(
                Sample::new(input.clone()).unwrap_err(),
                StatsError::NonFinite(_)
            ),
            "Sample::new must reject {}",
            name
        );
        assert!(
            matches!(
                classify_outliers(&input).unwrap_err(),
                StatsError::NonFinite(_)
            ),
            "classify must reject {}",
            name
        );
    }
}

#[test]
fn a11_empty_and_single_value_are_rejected() {
    assert_eq!(mean(&[]).unwrap_err(), StatsError::Empty);
    assert_eq!(var(&[]).unwrap_err(), StatsError::Empty);
    assert_eq!(mad(&[]).unwrap_err(), StatsError::Empty);
    assert_eq!(median(&[]).unwrap_err(), StatsError::Empty);
    assert_eq!(Sample::new(Vec::new()).unwrap_err(), StatsError::Empty);

    let single = [42.0];
    assert_eq!(mean(&single).unwrap_err(), StatsError::TooSmall(1));
    assert_eq!(var(&single).unwrap_err(), StatsError::TooSmall(1));
    assert_eq!(median(&single).unwrap_err(), StatsError::TooSmall(1));
    assert_eq!(mad(&single).unwrap_err(), StatsError::TooSmall(1));
    assert_eq!(
        Sample::new(vec![42.0]).unwrap_err(),
        StatsError::TooSmall(1)
    );
}

#[test]
fn a11_error_type_is_a_std_error() {
    let e = Sample::new(vec![f64::NAN, 1.0]).unwrap_err();
    let dyn_err: &dyn std::error::Error = &e;
    assert!(!dyn_err.to_string().is_empty());
}

#[test]
fn a11_two_element_sample_is_accepted() {
    let s = Sample::new(vec![1.0, 3.0]).unwrap();
    assert_eq!(s.mean().unwrap(), 2.0);
    assert_eq!(s.median().unwrap(), 2.0);
    assert_eq!(s.percentile(0.0).unwrap(), 1.0);
    assert_eq!(s.percentile(100.0).unwrap(), 3.0);
}

#[test]
fn sample_accessors_are_consistent() {
    let s = Sample::new(vec![3.0, 1.0, 2.0]).unwrap();
    assert_eq!(s.len(), 3);
    assert!(!s.is_empty());
    assert_eq!(s.min(), 1.0);
    assert_eq!(s.max(), 3.0);
    assert_eq!(s.as_slice(), &[3.0, 1.0, 2.0]);
    assert_eq!(s.as_sorted_slice(), &[1.0, 2.0, 3.0]);
    let collected: Vec<f64> = s.iter().copied().collect();
    assert_eq!(collected, vec![3.0, 1.0, 2.0]);
    let v: Vec<f64> = s.into();
    assert_eq!(v, vec![3.0, 1.0, 2.0]);
}

#[test]
fn outlier_label_ordering_and_display() {
    assert!(OutlierLabel::LowSevere < OutlierLabel::LowMild);
    assert!(OutlierLabel::LowMild < OutlierLabel::NotAnOutlier);
    assert!(OutlierLabel::NotAnOutlier < OutlierLabel::HighMild);
    assert!(OutlierLabel::HighMild < OutlierLabel::HighSevere);
    assert!(!OutlierLabel::NotAnOutlier.is_outlier());
    assert!(OutlierLabel::HighMild.is_outlier());
    assert_eq!(OutlierLabel::HighSevere.as_str(), "HighSevere");
    assert_eq!(format!("{}", OutlierLabel::LowMild), "LowMild");
}
