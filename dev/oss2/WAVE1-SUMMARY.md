# WAVE 1 総括 — catalog §2 (言語処理・コンパイラ) 全6OSS

- Supervisor: [akatsuki](v1) / 作業領域: `projects/software/oss2/` / 2026-10-10〜11 (utc+9)
- ユーザー指示: 解析・分析・RE・評価・クリーンルームリライト・セキュリティテストを全OSS分、全権委任
- **結果: 27成果物 (6OSS × 3ファセット) すべて ACCEPTED。全 clean-room crate のテストを Supervisor が WSL で独立再検証。**

## 1. 採用レジスタ (確定)

| OSS | ライセンス | 推奨分類 | 使う層 / 使わない層 | W crate (テスト数) |
|---|---|---|---|---|
| tree-sitter | MIT (ICU派生物同梱) | **採用+ラッパー** | 使う: 構文木・query・ハイライト。使わない: Lang パーサ中核 | tsmini (40) |
| LLVM | Apache-2.0 w/ LLVM Exceptions | **採用候補 (要比較)** | 使う: IR+最適化+JIT。注意: 公式非hardening・最適化のconst-time class | llvmmini (272) |
| MLIR | Apache-2.0 w/ exceptions | **保留 (defer)** | Lang 仕様確定まで投資しない。概念は mlirmini で内部保持 | mlirmini (67) |
| Cranelift | Apache-2.0/MIT | **採用候補 (要比較)** | 使う: CLIF生成+jit/object。条件: CVE運用 (pin+購読+生成検証) | cranemin (58, E2E as/ld 実行) |
| SWC | Apache-2.0 | **採用候補 (ラッパー)** | 使う: TS型除去パイプ。bang-runtime 中核とは分離 | swcmini (80) |
| Oxc | MIT | **採用候補 (ラッパー)** | 使う: lint/formatter/parser。使わない: 中核 | oxcmini (110) |

**テスト合計: 627件** (40+272+67+58+80+110)。全 crate 依存ゼロ・clean-room (来歴記録あり)。

## 2. 主要リスクと運用条件 (採用判断時に必達)

1. **LLVM**: 公式 SECURITY.md「tools are not hardened against malicious input」。非信頼 `.ll/.bc` は隔離+timeout。最適化の constant-time 破壊 class (CVE-2025-66442/23519) — 暗号/秘密分岐は opacity 必須。
2. **Cranelift**: 2026-04 batch に Critical CVE 2件 (miscompile→sandbox escape, CVE-2026-34971 等)。version pin + 上流 security 購読 + 生成コード検証。
3. **tree-sitter**: grammar の動的ロード (libloading) = サプライチェーン最重視面。信頼grammar許可リスト+SHA pin。
4. **MLIR**: 採用しない (過剰投資)。Lang が多段IR要件に達したら再評価。
5. **共通**: 全 crate で上流 major bump 追随コスト。MIT/Apache の notice 処理。

## 3. 副産物 (LunaLabs 技術資産)

- clean-room crate 6本 (parser/コード生成の教育・フォールバック兼、各OSSの設計が内部に蓄積)
- sparse clone 5種 + 構造調査 (llvm-project/wasmtime/swc/oxc/tree-sitter)
- 発見・修正された実バグ群 (各 DESIGN-NOTES §バグ節): dominator 初期集合・pass rewrites 順序・bumpカーソル未更新・for-head hoisting・深いネストDoS・flat chain stack overflow 等

## 4. Wave 2 提案 (ユーザー承認後に着手)

| 優先 | タスク | 狙い |
|---|---|---|
| P1 | Lang 向け backend 比較実測 (LLVM vs Cranelift vs cranemin) | 同一 toy 言語でIR生成→JIT/AOT を実行比較、採否データ |
| P1 | tree-sitter ラッパー最小実装 (Lang 用 grammar 実験) | ハイライト/query層の実装可能性実証 |
| P2 | oxc_linter/oxlint 評価ハーネス (bang-runtime コード品質) | SWC との 使い分け確定 |
| P2 | 各 crate の lint/CI 整備 (pre-commit で cargo test) | LunaLabs tools への組み込み |
| P3 | MLIR 再評価の条件定義 (多段IR要件が生じたら) | defer の解除条件明文化 |

## 5. 運用で起きた障害と対処 (記録)

1. provider rate limit (18体同時起動全滅) → 小波次+Supervisor直接作業
2. PATH の python スタブ化 → 実パス回避、hirune が tools 修正
3. 外部掃去 (untracked/tracked ファイル消失) → 即復元+即commit追跡化
4. parallel cherry-pick による projects/software/oss2 卷き戻し (96ファイル) → e658ebe から復旧 (3dfbc4e)
5. 私の commit ミス (pathspec なしで projects/software/oss6 巻込) → 報告+以後 pathspec commit のみ
6. OneDrive 上のファイル消失 (cranemin 作業中) → byte-exact 復元+再検証

## 6. 結論 (ユーザーへの回答)

catalog §2 の全6OSS について、解析・評価・セキュリティ・クリーンルーム再実装が完了しました。
**次の一手は Wave 2 の P1 (Lang backend 比較実測) です。着手のご指示を待ちます。**
