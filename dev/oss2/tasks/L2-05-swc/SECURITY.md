# L2-05 S SWC セキュリティ監査

- 実施日: 2026-10-11 (utc+9)
- 対象: https://github.com/swc-project/swc @ `b86e5c99f034e33b8bf85b2dd3a790c787fe9481` (sparse: crates + packages)
- 方法: (1) LICENSE 確認 (2) RUSTSEC/CVE 検索 (3) sparse 範囲 unsafe grep・parser LOC。**外部スキャン・負荷なし**。

## 1. ライセンス検証 (事実)

- repo root LICENSE: **Apache-2.0** (確認)。crates 単位でも同規約。
- 依存: swc_allocator (bumpalo 系) と swc_malloc (allocator 差し替え) — 派生物や同梱Cコードは本調査では未確認 (souce はあるが精査余地)。採用時に `cargo license`/cargo-vet で確認。

## 2. 既知脆弱性 (調査結果)

- RUSTSEC・CVE 検索: **swc クレート自身に対する公開 advisory は本調査範囲では確認できなかった** (RustSec の stack-overflow keyword 一覧にも swc はなし)。「ない」証明ではなく「見つからなかった」事実記録。
- docs.rs の known issues: 非UTF8コードポイントのエスケープ表現 (`\\` 後の null 文字) — 堅牢性の癖。セキュリティ脆弱性としての申告ではない。

## 3. 脅威モデル (推測・設計根拠あり)

| 攻撃者制御入力 | 経路 | リスク |
|---|---|---|
| **`.ts/.tsx/.js` ソース** | swc_ecma_parser (36.6k LOC, 手書き再帰下降) | 深いネストの式/文での **stack overflow (DoS)** の典型リスク。error recovery はあるが深さ制限は不明 (未確認懸念) |
| 非UTF8 ビット列 | lexer/escape 処理 | 上記 known-issues の経路。意図的悪用の可能性は低いが要監視 |
| WASM plugin | swc_plugin (wasmer/wasmtime) | サンドボックス境界。**使わなければ攻撃面ゼロ** |
| napi 境界 | node binding | FFI の境界 metamorphic。esbuild 的な信頼境界 |

## 4. ローカル静的検査 (事実・限界付き)

| crate | unsafe 件数 | 備考 |
|---|---|---|
| swc_ecma_lexer | **0** | 純 safe Rust |
| swc_ecma_parser | **0** | 36.6k LOC すべて safe (大きな安心材料) |
| swc_ecma_ast | 6 | derive 生成部中心 |
| swc_common | 28 | spans/sourcemap の低層 |

- 限界: clippy/ミライは未実行 (sparse clone で `cargo clippy` は可能にするも時間制約)。再帰深度の実測 (max_nesting テスト) は未実施 → **未確認懸念** として分離。

## 5. 所見 (重大度付き)

| ID | 重大度 | 所見 | 緩和案 |
|---|---|---|---|
| SW-01 | Medium | 再帰下降 parser の深いネストDoS懸念 (未確認) | 深さ上限を持つ利用側ラッパー (bang-runtime 側で nesting limit)、または事前のサイズ/深さチェック |
| SW-02 | Low | swc_malloc/swc_allocator の未精査 | 既定 allocator のまま利用・差し替えプラグインは使わない |
| SW-03 | Low | WASM plugin の攻撃面 | 利用しない (型除去は ts_fast_strip) |
| SW-04 | Info | parser に unsafe ゼロ (36.6k LOC) | Rust 安全性の実測的好材料 |
| SW-05 | Info | 公開 advisory なし (調査範囲) | 採用時に再検索 |

## 6. 受け入れ条件の証拠

- [x] ライセンス: LICENSE = Apache-2.0。
- [x] 既知脆弱性: RUSTSEC/CVE 検索 (該当なし) を記録。非UTF8 known issue を記載。
- [x] SAST: unsafe grep + parser LOC 実測。限界 (clippy/深度実測 未実施) を明記。
- [x] 脅威モデル・重大度・緩和案あり。SW-01 は「未確認懸念」として分離。
