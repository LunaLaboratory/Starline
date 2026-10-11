//! 受入条件 A4: Tukey フェンス (mild/severe・5 分類)。

use luna_bench_stats::stats::{classify_outliers, Sample, TukeyFences};

const A4_DATA: [f64; 6] = [1.0, 2.0, 3.0, 4.0, 5.0, 100.0];

#[test]
fn a4_tukey_fences_known_vector() {
    let s = Sample::new(A4_DATA.to_vec()).unwrap();
    let f = s.fences().unwrap();
    // q1 = 2.25, q3 = 4.75, iqr = 2.5
    assert_eq!(f.q1, 2.25);
    assert_eq!(f.q3, 4.75);
    assert_eq!(f.median, 3.5);
    assert_eq!(f.iqr, 2.5);
    // severe_low = q1 - 3*iqr = 2.25 - 7.5 = -5.25
    assert_eq!(f.severe_low, -5.25);
    // mild_low = q1 - 1.5*iqr = 2.25 - 3.75 = -1.5
    assert_eq!(f.mild_low, -1.5);
    // mild_high = q3 + 1.5*iqr = 4.75 + 3.75 = 8.5
    assert_eq!(f.mild_high, 8.5);
    // severe_high = q3 + 3*iqr = 4.75 + 7.5 = 12.25
    assert_eq!(f.severe_high, 12.25);
}

#[test]
fn a4_classifies_100_as_high_severe() {
    let s = Sample::new(A4_DATA.to_vec()).unwrap();
    let labels = s.classify().unwrap();
    assert_eq!(labels[5].as_str(), "HighSevere");
    assert_eq!(
        labels,
        vec![
            s.fences().unwrap().label_of(1.0),
            s.fences().unwrap().label_of(2.0),
            s.fences().unwrap().label_of(3.0),
            s.fences().unwrap().label_of(4.0),
            s.fences().unwrap().label_of(5.0),
            s.fences().unwrap().label_of(100.0),
        ]
    );
    assert_eq!(s.non_outlier_count().unwrap(), 5);
}

/// 5 分類すべてを踏むデータセット。
/// sorted = [-1000, -100, 10, 20, 30, 40, 50, 60, 150, 1000] (L=10, len=9)
/// q1 = 10 + 0.25*(20-10) = 12.5, q3 = 50 + 0.75*(60-50) = 57.5, iqr = 45
/// severe_low = -122.5, mild_low = -55, mild_high = 125, severe_high = 192.5
#[test]
fn a4_all_five_labels_are_reachable() {
    let data = [
        -1000.0, -100.0, 10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 150.0, 1000.0,
    ];
    let s = Sample::new(data.to_vec()).unwrap();
    let f = s.fences().unwrap();
    assert_eq!(f.q1, 12.5);
    assert_eq!(f.q3, 57.5);
    assert_eq!(f.iqr, 45.0);
    assert_eq!(f.severe_low, -122.5);
    assert_eq!(f.mild_low, -55.0);
    assert_eq!(f.mild_high, 125.0);
    assert_eq!(f.severe_high, 192.5);

    let labels = s.classify().unwrap();
    assert_eq!(
        labels,
        vec![
            luna_bench_stats::stats::OutlierLabel::LowSevere,
            luna_bench_stats::stats::OutlierLabel::LowMild,
            luna_bench_stats::stats::OutlierLabel::NotAnOutlier,
            luna_bench_stats::stats::OutlierLabel::NotAnOutlier,
            luna_bench_stats::stats::OutlierLabel::NotAnOutlier,
            luna_bench_stats::stats::OutlierLabel::NotAnOutlier,
            luna_bench_stats::stats::OutlierLabel::NotAnOutlier,
            luna_bench_stats::stats::OutlierLabel::NotAnOutlier,
            luna_bench_stats::stats::OutlierLabel::HighMild,
            luna_bench_stats::stats::OutlierLabel::HighSevere,
        ]
    );
}

#[test]
fn a4_label_boundaries_are_half_open() {
    // 加法合成したフェンス境界の直接テスト。
    let f = TukeyFences {
        q1: 10.0,
        median: 15.0,
        q3: 20.0,
        iqr: 10.0,
        severe_low: -20.0,
        mild_low: -5.0,
        mild_high: 35.0,
        severe_high: 50.0,
    };
    use luna_bench_stats::stats::OutlierLabel::*;
    assert_eq!(f.label_of(-20.1), LowSevere);
    assert_eq!(f.label_of(-20.0), LowMild); // 境界は mild 側
    assert_eq!(f.label_of(-5.1), LowMild);
    assert_eq!(f.label_of(-5.0), NotAnOutlier);
    assert_eq!(f.label_of(34.9), NotAnOutlier);
    assert_eq!(f.label_of(35.0), NotAnOutlier); // 境界は非外れ値側
    assert_eq!(f.label_of(35.1), HighMild);
    assert_eq!(f.label_of(50.0), HighMild);
    assert_eq!(f.label_of(50.1), HighSevere);
}

#[test]
fn a4_classify_preserves_input_order() {
    // 元の順序と 1:1 対応することを確認する。
    let data = vec![100.0, 1.0, 2.0, 3.0, 4.0, 5.0];
    let labels = classify_outliers(&data).unwrap();
    assert_eq!(labels.len(), data.len());
    assert_eq!(labels[0].as_str(), "HighSevere");
    assert!(labels[1..].iter().all(|l| !l.is_outlier()));
}

#[test]
fn a4_no_outliers_when_iqr_is_zero() {
    // 全て同値: iqr = 0 -> フェンスは一点に縮退し、全て NotAnOutlier 相当。
    let s = Sample::new(vec![5.0, 5.0, 5.0, 5.0]).unwrap();
    let labels = s.classify().unwrap();
    assert!(labels.iter().all(|l| l.as_str() == "NotAnOutlier"));
    assert_eq!(s.non_outlier_count().unwrap(), 4);
}

#[test]
fn a4_classify_rejects_nan() {
    let e = classify_outliers(&[1.0, f64::NAN, 3.0]).unwrap_err();
    assert!(matches!(e, luna_bench_stats::stats::StatsError::NonFinite(_)));
}
