//! 受入条件 A5 (ブートストラップ CI ゴールデンベクトル) / A6 (CI の意味論 = カバレッジ) / A12 (決定論)。

use luna_bench_stats::bootstrap::{
    bootstrap, bootstrap_slope, mixed_bootstrap_t, ConfidenceInterval, Distribution, PcgRng, Tails,
};
use luna_bench_stats::stats::{percentile, Sample, StatsError};
use luna_bench_stats::{compare, relative_change_with_ci, regression::fit_slope, t_test};

/// A5 用の固定サンプル (シード 0xC0FFEE, 10000 リサンプル)。
const A5_SAMPLE: [f64; 12] = [
    1.0, 2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 5.0, 6.0, 7.0, 9.0, 12.0,
];

fn a5_sample() -> Sample {
    Sample::new(A5_SAMPLE.to_vec()).unwrap()
}

// ---------------------------------------------------------------------------
// A12: 決定論 (同一 seed -> 同一結果)
// ---------------------------------------------------------------------------

#[test]
fn a12_same_seed_gives_identical_results() {
    let s = a5_sample();

    let a = bootstrap(&s, 2_000, 12345, |x| x.mean().unwrap()).unwrap();
    let b = bootstrap(&s, 2_000, 12345, |x| x.mean().unwrap()).unwrap();
    assert_eq!(a.values(), b.values());

    // 標準誤差・CI も完全一致
    assert_eq!(
        a.confidence_interval(0.95).unwrap(),
        b.confidence_interval(0.95).unwrap()
    );
    assert_eq!(a.standard_error().unwrap(), b.standard_error().unwrap());

    // PRNG 直接
    let mut p = PcgRng::new(7);
    let mut q = PcgRng::new(7);
    assert_eq!(p.next_u32(), q.next_u32());
}

#[test]
fn a12_different_seed_gives_different_results() {
    let s = a5_sample();
    let a = bootstrap(&s, 500, 1, |x| x.median().unwrap()).unwrap();
    let b = bootstrap(&s, 500, 2, |x| x.median().unwrap()).unwrap();
    assert_ne!(a.values(), b.values());
}

#[test]
fn a12_bootstrap_slope_and_mixed_are_deterministic() {
    let pts: Vec<(f64, f64)> = (1..=8).map(|i| (i as f64, 2.0 * i as f64 + 0.3)).collect();
    let a = bootstrap_slope(&pts, 800, 99).unwrap();
    let b = bootstrap_slope(&pts, 800, 99).unwrap();
    assert_eq!(a.values(), b.values());

    let x = Sample::new((1..=10).map(f64::from).collect::<Vec<_>>()).unwrap();
    let y = Sample::new((11..=20).map(f64::from).collect::<Vec<_>>()).unwrap();
    let d1 = mixed_bootstrap_t(&x, &y, 800, 4242).unwrap();
    let d2 = mixed_bootstrap_t(&x, &y, 800, 4242).unwrap();
    assert_eq!(d1.values(), d2.values());
}

#[test]
fn a12_full_compare_pipeline_is_deterministic() {
    let a = Sample::new(A5_SAMPLE.to_vec()).unwrap();
    let b = Sample::new(
        A5_SAMPLE
            .iter()
            .map(|v| v * 1.05)
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let r1 = compare(&a, &b, 1_000, 77, 0.95, 0.05, 0.01, Tails::Two).unwrap();
    let r2 = compare(&a, &b, 1_000, 77, 0.95, 0.05, 0.01, Tails::Two).unwrap();
    assert_eq!(r1, r2);
}

// ---------------------------------------------------------------------------
// A5: ゴールデンベクトル (自前リファレンス実装で確定した値)
// ---------------------------------------------------------------------------

#[test]
fn a5_golden_bootstrap_ci_vector() {
    let s = a5_sample();
    let dist = bootstrap(&s, 10_000, 0xC0FFEE, |x| x.mean().unwrap()).unwrap();

    let ci = dist.confidence_interval(0.95).unwrap();
    assert_eq!(dist.len(), 10_000);
    // ゴールデンベクトル (seed 0xC0FFEE / nresamples 10000 / PCG32 自前実装)
    assert_eq!(ci.lower, 3.37500000000000000);
    assert_eq!(ci.upper, 6.79166666666666696);
    assert_eq!(dist.standard_error().unwrap(), 0.86941111379526670);
    assert_eq!(dist.point_estimate().unwrap(), 4.91666666666666696);
    // CI は点推定を含む
    assert!(ci.contains(dist.point_estimate().unwrap()));
    assert!(ci.lower <= ci.upper);
}

#[test]
fn a5_golden_median_vector() {
    let s = a5_sample();
    let dist = bootstrap(&s, 10_000, 0xC0FFEE, |x| x.median().unwrap()).unwrap();
    let ci = dist.confidence_interval(0.95).unwrap();
    assert_eq!(ci.lower, 2.75000000000000000);
    assert_eq!(ci.upper, 6.50000000000000000);
}

#[test]
fn a5_ci_endpoints_follow_percentile_formula() {
    let s = a5_sample();
    let nresamples = 1_000;
    let dist = bootstrap(&s, nresamples, 5, |x| x.mean().unwrap()).unwrap();
    let values = dist.values();
    let ci = dist.confidence_interval(0.95).unwrap();
    // lb = P(2.5), ub = P(97.5) (type 7)
    let lb = percentile(&values.to_vec(), 2.5).unwrap();
    let ub = percentile(&values.to_vec(), 97.5).unwrap();
    assert_eq!(ci, ConfidenceInterval::new(lb, ub));
}

#[test]
fn a5_standard_error_matches_bootstrap_distribution_sd() {
    let s = a5_sample();
    let dist = bootstrap(&s, 5_000, 2024, |x| x.std_dev().unwrap()).unwrap();
    // 標準誤差 = ブートストラップ分布自体の不偏 SD
    let manual = luna_bench_stats::stats::std_dev(dist.values()).unwrap();
    assert_eq!(dist.standard_error().unwrap(), manual);
}

#[test]
fn a5_bootstrap_of_mean_approaches_sample_mean() {
    let s = a5_sample();
    let dist = bootstrap(&s, 4_000, 31337, |x| x.mean().unwrap()).unwrap();
    // ブートストラップ分布の中心は母サンプルの平均の近く
    let m = s.mean().unwrap();
    assert!((dist.point_estimate().unwrap() - m).abs() < 0.05);
}

#[test]
fn a5_confidence_level_validation() {
    let s = a5_sample();
    let dist = bootstrap(&s, 200, 1, |x| x.mean().unwrap()).unwrap();
    for cl in [0.0, 1.0, -0.5, 1.5, f64::NAN] {
        assert!(matches!(
            dist.confidence_interval(cl).unwrap_err(),
            StatsError::InvalidConfidenceLevel(_)
        ));
    }
    // 0 < cl < 1 は受理
    assert!(dist.confidence_interval(0.5).is_ok());
    assert!(dist.confidence_interval(0.999).is_ok());
}

#[test]
fn a5_zero_nresamples_is_rejected() {
    let s = a5_sample();
    assert!(matches!(
        bootstrap(&s, 0, 1, |x| x.mean().unwrap()).unwrap_err(),
        StatsError::Empty
    ));
    assert!(bootstrap_slope(&[(1.0, 1.0)], 0, 1).is_err());
    assert!(mixed_bootstrap_t(&s, &s, 0, 1).is_err());
}

#[test]
fn a5_distribution_rejects_non_finite_statistic_values() {
    // NaN を吐く統計量は Distribution を作れない (A11)。
    let s = a5_sample();
    let e = bootstrap(&s, 10, 1, |_| f64::NAN).unwrap_err();
    assert!(matches!(e, StatsError::NonFinite(_)));
    let e2 = bootstrap(&s, 10, 1, |_| f64::INFINITY).unwrap_err();
    assert!(matches!(e2, StatsError::NonFinite(_)));
    // Distribution::new の直接検証
    assert!(matches!(
        Distribution::new(vec![1.0, 2.0, f64::NAN]).unwrap_err(),
        StatsError::NonFinite(_)
    ));
    assert!(matches!(
        Distribution::new(Vec::new()).unwrap_err(),
        StatsError::Empty
    ));
}

// ---------------------------------------------------------------------------
// A6: CI の意味論 (95% CI が母平均を含む割合が 93%〜97%)
// ---------------------------------------------------------------------------

#[test]
fn a6_confidence_interval_coverage() {
    let mu = 100.0_f64;
    let sigma = 5.0_f64;
    let n = 100_usize;
    let nresamples = 500_usize;
    let trials = 1_000_usize;
    let seed = 0xA6C0_2424;

    let mut rng = PcgRng::new(seed);
    let mut covered = 0usize;
    for _ in 0..trials {
        let raw: Vec<f64> = (0..n).map(|_| mu + sigma * rng.normal()).collect();
        let sample = Sample::new(raw).unwrap();
        let dist = bootstrap(&sample, nresamples, seed, |s| s.mean().unwrap()).unwrap();
        let ci = dist.confidence_interval(0.95).unwrap();
        if ci.lower <= mu && mu <= ci.upper {
            covered += 1;
        }
    }

    let coverage = covered as f64 / trials as f64;
    eprintln!(
        "A6 coverage = {}/{} = {:.4}",
        covered, trials, coverage
    );
    assert!(
        (0.93..=0.97).contains(&coverage),
        "coverage {}% is outside the 93-97% acceptance band",
        coverage * 100.0
    );
}

#[test]
fn a6_wider_level_covers_more() {
    let mu = 10.0_f64;
    let sigma = 2.0_f64;
    let mut rng = PcgRng::new(9);
    let raw: Vec<f64> = (0..60).map(|_| mu + sigma * rng.normal()).collect();
    let s = Sample::new(raw).unwrap();
    let dist = bootstrap(&s, 400, 9, |x| x.mean().unwrap()).unwrap();
    let ci90 = dist.confidence_interval(0.90).unwrap();
    let ci99 = dist.confidence_interval(0.99).unwrap();
    assert!(ci99.lower <= ci90.lower);
    assert!(ci99.upper >= ci90.upper);
    assert!(ci99.width() > ci90.width());
}

// ---------------------------------------------------------------------------
// mixed bootstrap / p 値の補助検証
// ---------------------------------------------------------------------------

#[test]
fn mixed_bootstrap_all_identical_population_is_degenerate() {
    // プール母集団が完全に定値なら、どのリサンプルでも分散 0 -> welch_t は Err。
    let a = Sample::new(vec![1.0, 1.0, 1.0]).unwrap();
    let b = Sample::new(vec![1.0, 1.0, 1.0]).unwrap();
    let e = mixed_bootstrap_t(&a, &b, 50, 3).unwrap_err();
    assert_eq!(e, StatsError::Empty);
}

#[test]
fn mixed_bootstrap_keeps_only_finite_t() {
    let a = Sample::new(vec![1.0, 1.0, 1.0, 1.0]).unwrap();
    let b = Sample::new(vec![2.0, 2.0, 2.0, 2.0]).unwrap();
    // プールすると 1 と 2 が 4 個ずつ。ゼロ分散のリサンプルは除外される。
    let dist = mixed_bootstrap_t(&a, &b, 300, 5).unwrap();
    assert!(!dist.is_empty());
    assert!(dist.len() <= 300);
    assert!(dist.values().iter().all(|v| v.is_finite()));
}

#[test]
fn t_test_and_relative_change_smoke() {
    let a = a5_sample();
    let b = Sample::new(A5_SAMPLE.iter().map(|v| v * 1.2).collect::<Vec<_>>()).unwrap();
    let tt = t_test(&a, &b, 2_000, 11, Tails::Two).unwrap();
    assert!(tt.t.is_finite());
    assert!((0.0..=1.0).contains(&tt.p_value));
    assert_eq!(tt.distribution_size, 2_000);

    let rc = relative_change_with_ci(&a, &b, 1_000, 11, 0.95, 100).unwrap();
    assert!(rc.mean_change.is_finite());
    assert!(rc.median_change.is_finite());
    assert_eq!(rc.nresamples, 1_000);
    assert!(rc.mean_ci.lower <= rc.mean_ci.upper);

    // slope ブートストラップ
    let pts: Vec<(f64, f64)> = (1..=10).map(|i| (i as f64, 3.0 * i as f64)).collect();
    let sd = bootstrap_slope(&pts, 300, 3).unwrap();
    let fit = fit_slope(&pts).unwrap();
    assert!(sd.confidence_interval(0.95).unwrap().contains(fit.slope));
}
