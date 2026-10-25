# luna-bench-stats

Criterion 0.7.0 の**統計計算部**を、仕様のみから独立再実装 (クリーンルームリライト) した Rust クレート。

- ライセンス: `MIT OR Apache-2.0`
- 依存: **標準ライブラリのみ** (外部 crate ゼロ)
- edition 2021 / rust-version 1.80

## 目的

ベンチマークの計測値 (サンプル) から、criterion 0.7.0 が行っているのと**同じ定義**の
統計量を、外部依存なし・決定論的に算出すること。

- 平均 / 不偏分散 / 標準偏差 / 中央値 / MAD (1.4826 倍) / SD% / MAD%
- percentile (type 7 線形補間) / 四分位数
- Tukey フェンスによる外れ値 5 分類
- ブートストラップ (復元抽出) によるパーセンタイル信頼区間・標準誤差・p 値
- mixed ブートストラップ + Welch の t 検定
- 相対変化 (mean / median) とその CI・変化判定
- 原点通過 OLS の slope と**修正版 r²**

## 仕様の出所

数式・定義・受入条件は**すべて**下記 1 ファイルのみに基づく。

`projects/software/oss4/reports/07-criterion-analysis.md` (LunaLabs 内部、カテゴリ A 解析レポート)

| 節 | 内容 |
|---|---|
| §3.1 | 平均 / 不偏分散 / 標準偏差 / MAD (1.4826 倍) |
| §3.2 | percentile 線形補間 (type 7) |
| §3.3 | Tukey 法 (mild/severe フェンス・5 分類) |
| §3.4 | ブートストラップ (nresamples 復元抽出・2.5/97.5 パーセンタイル CI・標準誤差 = ブートストラップ分布の SD) |
| §3.5 | Welch t・mixed bootstrap p 値・相対変化 |
| §3.6 | slope (原点通過 OLS: Σxy/Σx²) と修正版 r² |

**クリーンルーム宣言**: criterion のソースコードは一切参照していない (clone・閲覧とも)。
レポートに書かれた数式・定義・受入条件 A1-A12 のみを入力として実装した。

## 使い方

```rust
use luna_bench_stats::bootstrap::Tails;
use luna_bench_stats::stats::Sample;
use luna_bench_stats::{compare, regression::fit_slope};

fn main() -> Result<(), luna_bench_stats::StatsError> {
    // 1 変量の記述統計
    let s = Sample::new(vec![1.0, 2.0, 2.5, 3.0, 3.5, 4.0])?;
    println!("mean     = {}", s.mean()?);
    println!("median   = {}", s.median()?);
    println!("mad      = {}", s.mad()?);
    println!("p95      = {}", s.percentile(95.0)?);
    println!("sd_percent = {}", s.std_dev_percent()?);

    // Tukey 外れ値分類 (分類のみ・統計からは除外しない)
    for (i, label) in s.classify()?.iter().enumerate() {
        println!("  [{}] {} -> {}", i, s.as_slice()[i], label);
    }

    // ブートストラップ 95% CI
    let dist = luna_bench_stats::bootstrap::bootstrap(
        &s, 10_000, 0xC0FFEE, |x| x.mean().unwrap(),
    )?;
    let ci = dist.confidence_interval(0.95)?;
    println!("mean 95% CI = [{}, {}] (se = {})", ci.lower, ci.upper, dist.standard_error()?);

    // 比較 (Welch t + 相対変化)
    let b = Sample::new(vec![1.1, 2.2, 2.75, 3.3, 3.85, 4.4])?;
    let c = compare(&s, &b, 10_000, 1, 0.95, 0.05, 0.01, Tails::Two)?;
    println!("t = {}, p = {}, change = {:+.2}% -> {}",
        c.t_test.t, c.t_test.p_value, c.relative.mean_change * 100.0, c.verdict);

    // 回帰 (原点通過 OLS + 修正版 r²)
    let f = fit_slope(&[(1.0, 1.1), (2.0, 1.9), (3.0, 3.2), (4.0, 3.8)])?;
    println!("slope = {}, r^2 = {}", f.slope, f.r_squared);
    Ok(())
}
```

### モジュール対応

| ファイル | 仕様 | 主な公開 API |
|---|---|---|
| `src/stats.rs` | §3.1-§3.3 | `Sample`, `mean`, `var`, `std_dev`, `median`, `percentile`, `quartiles`, `mad`, `TukeyFences`, `OutlierLabel`, `StatsError` |
| `src/bootstrap.rs` | §3.4 | `PcgRng`, `bootstrap`, `Distribution`, `ConfidenceInterval`, `standard_error`, `p_value`, `Tails` |
| `src/compare.rs` | §3.5 | `welch_t`, `t_test`, `relative_change`, `relative_change_with_ci`, `compare`, `Verdict` |
| `src/regression.rs` | §3.6 | `fit_slope`, `slope`, `r_squared`, `SlopeFit` |

### エラーハンドリング

全 fallible API は `Result<T, StatsError>` を返す。`StatsError` は

- `Empty` — 空入力
- `TooSmall(n)` — 2 要素未満
- `NonFinite(i)` — NaN / 無限値
- `InvalidPercentile(p)` — p が `[0, 100]` 外
- `InvalidConfidenceLevel(cl)` — cl が `(0, 1)` 外
- `Degenerate(msg)` — 数学的に未定義 (例: `Σx² = 0`、`ss_tot = 0`、Welch t の分母 0)

パニックせず、NaN を無言で伝搬しない。

## 非目標 (実装しないもの)

- プロット (gnuplot / plotters) / HTML レポート / CLI / ファイル I/O
- cargo-criterion 接続、外部プロファイラ起動
- `Bencher` の計測ループ本体 (warmup・iteration_counts・Linear/Flat/Auto 選択)
- KDE (Gaussian + Silverman)。仕様 §3.7 は「推定値の計算には使われない補助」であり本クレートのスコープ外
- ブートストラップの並列化 (rayon 等)。逐次実装のみ
- BCa / Studentized 補正付き CI。**基本 (percentile) ブートストラップ法のみ**

## 既知制限

1. **乱数系列は upstream とは一致しない**。自前実装の PCG-XSH-RR (`PcgRng`) を使うため、
   同じ seed でも criterion とは別のブートストラップ標本が得られる。したがって **CI の値が
   上流とビット単位で一致することは目的としていない**。一致性はゴールデンベクトル
   (`tests/bootstrap_tests.rs::a5_golden_bootstrap_ci_vector`) と A5 の要件
   (自前リファレンス実装で確定したゴールデンファイル) で担保する。
2. **相対変化のブートストラップ chunk サイズ**。仕様 §3.5 は「a のリサンプルは chunk ごとに
   1 回、b は反復ごとに再抽出」とだけ書いており数値規定がない。既定 `DEFAULT_CHUNK_SIZE = 100`
   を採用している。chunk サイズを変えると CI は統計的に変わるが、決定論性 (A12) は保たれる。
3. **Welch-Satterthwaite の自由度**は仕様に定義がないため出力しない。
4. **標準誤差は不偏 (n-1) 標準偏差**。リサンプル数が多いため母標準偏差との差は無視できる。
5. **外れ値は分類のみ**。仕様 §3.3 のとおり、統計計算からは除外しない (設計どおり)。
6. 平均・分散の和は素直な累積 (Kahan 補正なし)。仕様 §3.1 の記載どおり。
7. `Sample::new` は 2 要素以上を要求する。1 要素サンプルは `TooSmall(1)` を返す
   (仕様 §3.1 の「要素数 2 以上」不変条件に対応)。
8. **r² は負値になり得る**。原点通過直線より平均直線の方が良い場合、`1 - ss_res/ss_tot` は
   負になる (数学的に正しい)。
9. ソートは `sort_unstable_by`。NaN は `Sample::new` で拒否済みなので等値比較フォールバックは
   防御用。

## 開発

```bash
cargo test               # 84 テスト (A1-A12)
cargo test --release     # A6 カバレッジ試験を高速化したい場合
```

- `target/` はコミットしないこと。
- `Cargo.lock` はライブラリクレートのため commit 不要 (commit ポリシーは Supervisor 判断)。

## 関連

- 仕様: `projects/software/oss4/reports/07-criterion-analysis.md`
- 再実装レポート: `projects/software/oss4/reports/17-b01-criterion-stats-rewrite.md`
