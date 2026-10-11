# L2-06 S Oxc セキュリティ監査

- 実施日: 2026-10-11 (utc+9)
- 対象: https://github.com/oxc-project/oxc @ `7730e14c8e4dbf029a912b2e582b6d917801140d` (sparse: crates)
- 方法: (1) LICENSE 確認 (2) RUSTSEC/CVE 検索 (3) unsafe 棚卸し (grep 件数)。**外部スキャン・負荷なし**。

## 1. ライセンス検証 (事実)

- repo root LICENSE: **MIT** (SWC の Apache-2.0 より制限が緩い。notice のみで利用可)。

## 2. 既知脆弱性 (調査結果)

- RUSTSEC・CVE 検索: **oxc クレートに対する公開 advisory は本調査範囲では確認できなかった**。「ない」証明ではなく「見つからなかった」事実記録。
- 一般論 (RustSec 2026 report): unsoundness は "safe API の危険" に移行傾向。oxc の unsafe 集積 (allocator) はこの文脈で注視対象。

## 3. ローカル静的検査 (事実・限界付き)

| crate | unsafe 件数 | 備考 |
|---|---|---|
| oxc_allocator | **106** (16.3k LOC) | bump arena のため unsafe 集積は**設計上当然**。各 unsafe の安全根拠が命 |
| oxc_semantic | 18 | scope/symbol の生ポインタ |
| oxc_parser | 9 | 比較的少ない |
| oxc_ast | 1 | Zig 生成由来 |
| oxc_linter | 2 | 少ない |

- 限界: 各 unsafe ブロックの根拠精査は未実施 (106件)。Miri 未実行。深掘り時に allocator の契約レビューを推奨。

## 4. 脅威モデル (推測・設計根拠あり)

| 攻撃者制御入力 | 経路 | リスク |
|---|---|---|
| **JS/TS ソース** | oxc_parser (→ arena AST) | 深いネスト DoS (parser 再帰)、不正 escape |
| **利用側の API 誤用** | oxc_allocator の参照 (arena 寿命に依存) | arena 解放後の参照 (use-after-free 相当) — **106 unsafe の契約違反時に深刻**。safe API 経由なら原則安全 |
| napi / oxlint バイナリ | node 境界・配布 | サプライチェーン (npm 経由のバイナリ配布) |
| linter config | oxc 設定 | 設定インジェクション (ローカルファイル) |

## 5. 所見 (重大度付き)

| ID | 重大度 | 所見 | 緩和案 |
|---|---|---|---|
| OX-01 | Medium | arena unsafe 106件 — 契約違反時の UAF 相当 | safe API のみ利用 (Allocator ハンドル経由)。自前 oxcmini (L2-06-W) では unsafe 最小化+根拠コメントを義務化 |
| OX-02 | Low-Medium | 深いネストDoS (未確認懸念) | 深さ上限ラッパー |
| OX-03 | Low | npm バイナリ配布・napi 境界 | crates から cargo 利用を優先 |
| OX-04 | Info | advisory なし (調査範囲) | 採用時再検索 + cargo audit |

## 6. 受け入れ条件の証拠

- [x] ライセンス: MIT (LICENSE 確認)。
- [x] 既知脆弱性: RUSTSEC/CVE 検索 (該当なし) を記録。
- [x] SAST: unsafe grep 件数 + allocator LOC 実測。限界 (Miri/契約精査 未実施) を明記。
- [x] 脅威モデル・重大度・緩和案あり。OX-02 は未確認懸念として分離。
