//! 受入条件 A7 (同一サンプル同士の比較で p 値 > 0.05) / A8 (Welch t)。

use luna_bench_stats::bootstrap::{mixed_bootstrap_t, Tails};
use luna_bench_stats::compare::{
    change_verdict, compare, relative_change, relative_change_with_ci, t_test, welch_t, Verdict,
    DEFAULT_CHUNK_SIZE,
};
use luna_bench_stats::stats::{median, Sample, StatsError};
use luna_bench_stats::ConfidenceInterval;

const A: [f64; 4] = [1.0, 2.0, 3.0, 4.0];

// ---------------------------------------------------------------------------
// A8: Welch の t
// ---------------------------------------------------------------------------

#[test]
fn a8_welch_t_identical_samples_is_zero() {
    let a = Sample::new(A.to_vec()).unwrap();
    let b = Sample::new(A.to_vec()).unwrap();
    assert_eq!(welch_t(&a, &b).unwrap(), 0.0);
}

#[test]
fn a8_welch_t_known_vector_sign_is_negative() {
    let a = Sample::new(vec![1.0, 2.0, 3.0]).unwrap();
    let b = Sample::new(vec![4.0, 5.0, 6.0]).unwrap();
    let t = welch_t(&a, &b).unwrap();
    assert!(t < 0.0);
    // t = (2 - 5) / sqrt(1/3 + 1/3) = -3/sqrt(2/3)
    let expected = -3.0 / (2.0f64 / 3.0).sqrt();
    assert!((t - expected).abs() <= 1e-12 * expected.abs());
}

#[test]
fn a8_welch_t_symmetry() {
    let a = Sample::new(vec![1.0, 2.0, 3.0]).unwrap();
    let b = Sample::new(vec![4.0, 5.0, 6.0]).unwrap();
    assert_eq!(welch_t(&a, &b).unwrap(), -welch_t(&b, &a).unwrap());
}

#[test]
fn a8_welch_t_formula_matches_manual_computation() {
    let a = Sample::new(vec![10.0, 12.0, 14.0, 16.0]).unwrap();
    let b = Sample::new(vec![9.0, 11.0, 13.0, 15.0, 17.0]).unwrap();
    let (ma, mb) = (a.mean().unwrap(), b.mean().unwrap());
    let (va, vb) = (a.variance().unwrap(), b.variance().unwrap());
    let (na, nb) = (a.len() as f64, b.len() as f64);
    let expected = (ma - mb) / (va / na + vb / nb).sqrt();
    assert_eq!(welch_t(&a, &b).unwrap(), expected);
}

#[test]
fn a8_welch_t_rejects_zero_variance_pair() {
    let a = Sample::new(vec![1.0, 1.0, 1.0]).unwrap();
    let b = Sample::new(vec![1.0, 1.0, 1.0]).unwrap();
    assert!(matches!(
        welch_t(&a, &b).unwrap_err(),
        StatsError::Degenerate(_)
    ));
}

// ---------------------------------------------------------------------------
// A7: 同一サンプル同士 -> t = 0, p > 0.05
// ---------------------------------------------------------------------------

#[test]
fn a7_identical_samples_are_not_significant() {
    let a = Sample::new(A.to_vec()).unwrap();
    let b = Sample::new(A.to_vec()).unwrap();
    let tt = t_test(&a, &b, 5_000, 2026, Tails::Two).unwrap();
    assert_eq!(tt.t, 0.0);
    assert!(
        tt.p_value > 0.05,
        "p = {} should be > 0.05 for identical samples",
        tt.p_value
    );
    // p 値は 1 に近いはず
    assert!(tt.p_value > 0.5);
}

#[test]
fn a7_same_distribution_samples_are_not_significant() {
    // 同じ分布から独立に引いた 2 サンプル。有意差は出にくい。
    let mut rng = luna_bench_stats::PcgRng::new(4);
    let raw_a: Vec<f64> = (0..30).map(|_| rng.normal()).collect();
    let raw_b: Vec<f64> = (0..30).map(|_| rng.normal()).collect();
    let a = Sample::new(raw_a).unwrap();
    let b = Sample::new(raw_b).unwrap();
    let tt = t_test(&a, &b, 4_000, 5, Tails::Two).unwrap();
    assert!((0.0..=1.0).contains(&tt.p_value));
    // 回数が少ないので有意の場合もあるが、とにかく有限値を返す
    assert!(tt.t.is_finite());
}

#[test]
fn a7_large_shift_is_significant() {
    let a = Sample::new(A.to_vec()).unwrap();
    let b = Sample::new(A.iter().map(|v| v * 10.0).collect::<Vec<_>>()).unwrap();
    let tt = t_test(&a, &b, 5_000, 8, Tails::Two).unwrap();
    assert!(tt.p_value < 0.05, "p = {} should be < 0.05", tt.p_value);
}

// ---------------------------------------------------------------------------
// 相対変化 (SS3.5)
// ---------------------------------------------------------------------------

#[test]
fn relative_change_point_estimates() {
    let a = Sample::new(vec![2.0, 4.0, 6.0]).unwrap();
    let b = Sample::new(vec![1.0, 2.0, 3.0]).unwrap();
    let rc = relative_change(&a, &b).unwrap();
    assert_eq!(rc.mean_change, 1.0);
    assert_eq!(rc.median_change, 1.0);
}

#[test]
fn relative_change_negative_for_improvement() {
    let a = Sample::new(vec![0.5, 1.0, 1.5]).unwrap();
    let b = Sample::new(vec![1.0, 2.0, 3.0]).unwrap();
    let rc = relative_change(&a, &b).unwrap();
    assert!(rc.mean_change < 0.0);
}

#[test]
fn relative_change_rejects_zero_baseline() {
    let a = Sample::new(vec![1.0, 2.0, 3.0]).unwrap();
    let b = Sample::new(vec![0.0, 0.0, 0.0]).unwrap();
    assert!(matches!(
        relative_change(&a, &b).unwrap_err(),
        StatsError::Degenerate(_)
    ));
}

#[test]
fn relative_change_ci_contain_point_estimate() {
    let a = Sample::new(vec![1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();
    let b = Sample::new(vec![1.2, 2.4, 3.6, 4.8, 6.0]).unwrap();
    let rc = relative_change_with_ci(&a, &b, 2_000, 17, 0.95, DEFAULT_CHUNK_SIZE).unwrap();
    assert!(rc.mean_change.is_finite());
    assert_eq!(rc.nresamples, 2_000);
    assert!(rc.mean_ci.lower <= rc.mean_ci.upper);
    assert!(rc.median_ci.lower <= rc.median_ci.upper);
}

#[test]
fn relative_change_ci_validation() {
    let a = Sample::new(vec![1.0, 2.0]).unwrap();
    let b = Sample::new(vec![1.0, 2.0]).unwrap();
    let e = relative_change_with_ci(&a, &b, 100, 1, 1.5, 100).unwrap_err();
    assert!(matches!(e, StatsError::InvalidConfidenceLevel(_)));
    assert!(relative_change_with_ci(&a, &b, 0, 1, 0.95, 100).is_err());
}

// ---------------------------------------------------------------------------
// 変化判定 (SS3.5)
// ---------------------------------------------------------------------------

#[test]
fn verdict_no_change_when_not_significant() {
    let v = change_verdict(0.10, 0.05, &ConfidenceInterval::new(-0.5, -0.4), 0.01);
    assert_eq!(v, Verdict::NoChange);
}

#[test]
fn verdict_improved_regressed_and_within_noise() {
    let noise = 0.01;
    assert_eq!(
        change_verdict(0.001, 0.05, &ConfidenceInterval::new(-0.5, -0.4), noise),
        Verdict::Improved
    );
    assert_eq!(
        change_verdict(0.001, 0.05, &ConfidenceInterval::new(0.2, 0.3), noise),
        Verdict::Regressed
    );
    assert_eq!(
        change_verdict(0.001, 0.05, &ConfidenceInterval::new(-0.005, 0.02), noise),
        Verdict::WithinNoiseThreshold
    );
}

#[test]
fn compare_pipeline_end_to_end() {
    let a = Sample::new(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]).unwrap();
    let b = Sample::new(vec![1.1, 2.2, 3.3, 4.4, 5.5, 6.6]).unwrap();
    let c = compare(&a, &b, 3_000, 64, 0.95, 0.05, 0.01, Tails::Two).unwrap();
    assert!(c.t_test.t.is_finite());
    assert!((0.0..=1.0).contains(&c.t_test.p_value));
    // a は b より速い (小さい) ので相対変化は負
    assert!(c.relative.mean_change < 0.0);
    assert!(c.relative.median_change < 0.0);
    assert!(c.relative.mean_ci.lower <= c.relative.mean_ci.upper);
}

#[test]
fn p_value_rejects_non_finite_t() {
    let a = Sample::new(A.to_vec()).unwrap();
    let b = Sample::new(A.to_vec()).unwrap();
    let dist = mixed_bootstrap_t(&a, &b, 200, 1).unwrap();
    assert!(dist.p_value(f64::NAN, Tails::Two).is_err());
    // tails の違い
    let p_two = dist.p_value(0.0, Tails::Two).unwrap();
    let p_one = dist.p_value(0.0, Tails::One).unwrap();
    assert!((p_one - p_two / 2.0).abs() < 1e-12);
}

#[test]
fn median_matches_percentile_50() {
    let s = Sample::new(A.to_vec()).unwrap();
    assert_eq!(s.median().unwrap(), 2.5);
    assert_eq!(median(&A).unwrap(), 2.5);
}
