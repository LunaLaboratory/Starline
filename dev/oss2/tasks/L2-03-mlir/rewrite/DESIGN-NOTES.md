# DESIGN-NOTES — mlirmini clean-room work record

実施日: 2026/10/11 (utc+9) / タスク: L2-03 facet W / OSS: MLIR
成果物: Rust crate `mlirmini` (このディレクトリ)

## 1. クリーンルーム宣言

本 crate は **LLVM/MLIR プロジェクトのソースコードを一切参照・複製・翻訳していない
独立した実装** である。

- llvm-project の clone / sparse checkout は行っていない (依存ゼロ・std のみ)
- 上流の C++ ソース・ヘッダ・テストは読んでいない
- MLIR の**公開ドキュメント一般で説明されているコンセプト**と、公開論文で
  説明されている IR 設計の考え方からのみ設計を導出した

類似性の懸念: 公開された**概念名・テキスト文法**は互換を意図して同じ形をとるが
(これは mlirmini の目的である toy サブセット再現に必要)、データ構造・アルゴリズム・
実装コードはすべて独自である。停止基準に該当する懸念は現時点でなし。

## 2. 参考にした公開資料 (来歴)

一次資料として参照した **公開** の資料 (いずれも実装時点で Web からの再取得は
行わず、公開ドキュメントとして一般に知られている内容からの導出):

| # | 資料 | 種別 | 得たもの |
|---|------|------|---------|
| 1 | https://mlir.llvm.org/docs/ (LangRef 含む) | 公式公開ドキュメント | op の多相的 (generic) な print/parse、region、block 引数、type/attribute の分類、generic 形式の文法 |
| 2 | https://mlir.llvm.org/docs/Tutorials/Toy/ | 公式公開チュートリアル | toy dialect の構造的发想 (const/add/mul/return/func の最小方言) |
| 3 | https://mlir.llvm.org/docs/Rationale/ 等 | 公式公開ドキュメント | region の分類 (SSACFG / graph)、IsolatedFromAbove の意味 |
| 4 | https://mlir.llvm.org/docs/PatternRewriting/ | 公式公開ドキュメント | pattern の benefit 駆動適用・適用順序・match failure の考え方 |
| 5 | Lattner et al., "MLIR: A Compiler Infrastructure for the End of Moore's Law" (CGO 2021, 公開論文) | 論文 | MLIR の設計動機: op を中心とした IR、dialect 拡張、progressive lowering |

なお facet S/R の成果物 (ANALYSIS.md / SECURITY.md) とは**相互に読んでいない**
(BRIEF 規約: 書き込みのみ独立。情報参照も clean-room 性維持のため行っていない)。

## 3. 設計マッピング (コンセプト → mlirmini の実装選択)

| MLIR の公開コンセプト | mlirmini の実装 | 根拠・差分の说明 |
|----------------------|----------------|-----------------|
| Operation (opcode 名・operands・results・attributes・regions) | `ir.rs` `Operation` | Arena に入れ `OpId` で参照 (上流は intrusive list と生ポインタ。別実装) |
| Value = result か block arg を指す参照 | `Value { id, ty }` + `values` テーブル (`ValueDef`) | Copy でなく Clone (Type がネストするため)。id 不変性は Arena で保証 |
| Type / Attribute | enum `Type`, enum `Attribute` + `Vec<(k,v)>` 属性 | 素の enum + map 相当 (スコープ指定どおりの単純化) |
| Block 引数 | `Block { args, ops }` | func の signature args がそのまま block args |
| Region (入れ子) | `Region { kind, blocks }` | graph / ssacfg の二種。上流の分類概念を踏襲 |
| graph region / SSACFG region | `RegionKind::Graph/SsaCfg` + verifier 規則 | terminator 要求・単一ブロック要求を検証 |
| generic op の print/parse (`"dial.op"(%a) {attrs} : (t) -> r`) | `print.rs` / `parse.rs` generic 形式 | 上流と互換の玩具文法。未登録 dialect は quoted 形式 |
| カスタム assembly 形式 + generic フォールバック | `Dialect::print_op/parse_op` が `None` で fallback | toycalc は全 op custom、未登録 op は generic |
| IsolatedFromAbove | `Dialect::isolated_from_above_ops` + verifier の scope リセット | toycalc.func を isolated に指定 |
| value 採番 (`%0`, `%1`, ...) | `print.rs` `AsmState` (pre-order walk, op 結果は自 region 内の後) | parser の encounter 順採番と一致するよう設計 |
| verifier の行番号付き error | `verify.rs` `VerifyError { op, line, message }` | op 名 + parse 時の行番号を保持 (列番号は非対応) |
| PatternBenefit | `RewritePattern::benefit() -> i64` (降順適用) | 数値比較のみの単純化 (上流は benefit + specificity) |
| match failure | `PatternResult::MatchFailure` (他 pattern を試行) | |
| fixpoint 反復 driver | `rewrite.rs` `RewriteDriver::run` | snapshot ops → 全 pattern → 収穂まで反復。max_iterations で非収束報告 |
| dead op 除去 (canonicalizer 的) | `cleanup_dead_ops` (pure-op whitelist) | trait/side-effect 解析は未実装のため whitelist |

## 4. 上流と**意図的に違える**点

1. **Arena + id**: safe Rust でポインタ安定性を出すため。削除は tombstone。
2. **字面 SSA dominance**: `verify.rs` は lexical dominance (block まで)。
   真の CFG dominance 解析は facet W のスコープ外。
3. **generic region の `({...})` 表記**: `{}` は曖昧なため attr dict 専用。
4. **i1 も const に対応**: MLIR の `arith.constant` が signless int 一般を
   汲む点に合わせ、整数型なら const result を許可。
5. **depth 上限**: 上流に同種の上限はあるが値は独自 (region 64 / attr 64)。
   セキュリティ境界として递归前に打ち切る。

## 5. 作業環境と検証

- Rust 1.99.0 / cargo 1.99.0, WSL Ubuntu-24.04 (x86_64), 空きメモリ約 15 GB
- 実行コマンド (リポジトリルートから):

```bash
wsl -- bash -lc 'cd /mnt/c/Users/neko-/OneDrive/*/GitHub/Alice/projects/software/oss2/tasks/L2-03-mlir/rewrite && cargo test'
```

- 結果 (2026/10/11): **67 passed, 0 failed** (unit 19 + deep_nest 6 + ir_core 8
  + rewrite 10 + roundtrip 9 + verifier 15, doctest ok)。失敗出力の記録義務は
  発生なし (全パス)。
- Windows コンソールが cp932 のため、テスト出力の閲覧時に表示化け (0 落ち) を
  確認。ファイル実体は無事であり、再実行で確認済み (報告の透明性のため記録)。

## 6. ファイル別実装メモ

| ファイル | 内容 |
|---------|------|
| `src/ir.rs` | Arena 型 IR、採番しない id、`replace_all_uses`, `erase_op` (tombstone) |
| `src/dialect.rs` | `Dialect` trait (owns/print/parse/verify/terminator/isolated), `DialectRegistry` (dialect_for_op は prefix 分割) |
| `src/dialect/builtin.rs` | `builtin.module` の custom print/parse |
| `src/toycalc.rs` | toycalc 6 op の custom print/parse/verify + `ToycalcBuilder` |
| `src/print.rs` | `AsmState` 採番、generic/custom printer, `print_region_body` |
| `src/parse.rs` | lexer (comments/strings/float/negative) + recursive descent, depth bounds |
| `src/verify.rs` | 巡回検証 (structure / semantics / SSA visible set / isolation) |
| `src/rewrite.rs` | pattern trait, driver, 既定 toycalc パターン, cleanup, テスト用 pattern |
| `src/main.rs` | CLI (verify/print/rewrite/demo) |
