# L2-03 R MLIR (解析・リバースエンジニアリング・評価)

- 実施日: 2026-10-11 (utc+9)
- 対象: https://github.com/llvm/llvm-project/tree/main/mlir — 公式 LangRef (`mlir/docs/LangRef.md`, main) + 公開ドキュメント。ローカルは llvm-project sparse clone 内に **mlir/ は含まれない** (L2-02 と共有 clone の sparse set 対象外)。ソース読みは未実施のため、コード言及は LangRef・公式 docs ベース。
- 結果サマリ: 均一な Operation + block 引数 + region の3階層、dialect によるop/type/attr の拡張、Traits/Interfaces による汎用変換、dialect conversion による多段lowering。Lang の将来の高水準IR候補だが、早期採用コストは重い。

---

## 1. 全体構成 (LangRef・公式 docs の事実)

```
mlir/
├── include/mlir/IR     Operation/Block/Region/Value/Type/Attribute の中核 + 汎用print/parse
├── lib/IR             中核実装 + Verifier
├── lib/Parser, lib/AsmParser   テキスト形式 (generic + custom assembly)
├── lib/BytecodeReader/Writer    compact serialized form
├── lib/Dialect        dialect 登録・conversion フレームワーク
├── lib/Interfaces     Traits/Interfaces (検証制約・特性表現)
├── lib/Pass, lib/Transforms  Pass 基盤・canonicalizer・dialect conversion
├── tools/mlir-tblgen, include/mlir/IR/OpBase.td  ODS (TableGen によるop定義)
├── lib/Conversion     主要 lowering (arith/memref→LLVM dialect 等)
├── test/              FileCheck ベーステスト文化
└── python/            Python bindings
```

データフロー:

```
高水準 AST/グラフ --[builder]--> Operation (dialect: tensor/linalg/affine/tosa...)
  --[canonicalize/pattern rewrite]--> 正規化・融合 (Traits/Interfaces で汎用化)
  --[dialect conversion]--> 下位 dialect へ逐次 lowering
  --[LLVM dialect 変換]--> LLVM IR (L2-02)
```

## 2. 中核概念 (RE、LangRef の事実)

1. **均一な Operation**: op名 (文字列)・結果・オペランド・**properties** (op直結データ)・**属性辞書** (inherent/discardable の区別)・successor・**region**。dialect が自由にopを拡張。generic form (`"Foo"(a, b) : (i32,i32)->i64`) と custom assembly form を併存。
2. **Block は引数を持つ**: PHI ではなく block args でSSA (`^bb0(%a: i64)`)。入口blockの引数=region引数。
3. **Region**: SSACFG (制御フロー) と Graph (順不同・フィードバック可) の2種類。region semantics は包含 op が定義。値のスコープは hierarchical (`IsolatedFromAbove` trait で隔離)。
4. **Traits/Interfaces**: op意味の抽象記述。「任意のpass×任意のop」の組合せ爆発を回避する設計の要。verification 制約も trait で表現。
5. **Dialect**: namespace 付きで op/type/attribute を定義。**DialectConversion フレームワーク**で dialect 間・内の変換。代表: func/arith/memref/affine/tensor/linalg/vector/gpu/llvm/spirv/tosa。
6. **型システム**: 開放 (dialect 型 + builtin: i32/f32/index/function/tensor/memref/vector + エイリアス)。**token 型** (副作用伝達のためのゼロデータ型)。
7. **直列化**: テキスト round-trip (EBNF grammar 保証) + **bytecode** 形式 (compact) + IR versioning (dialect 単位の upgrade hook)。

## 3. 公開 API

| 面 | 内容 |
|---|---|
| C++ | Operation/OpBuilder/Pattern/PassManager/ConversionTarget 等 (mlir/include) |
| C API (mlir-c) | dialect・op・parse の薄い安定ラッパ |
| Python bindings | .mlir 生成・解析・簡易変換 |
| mlir-opt / mlir-cpu-runner | CLI 実験基盤 (採用評価の再現に有用) |

## 4. 評価 (LunaLabs 視点)

| 評価軸 | 所見 |
|---|---|
| 適用層 | Lang の**将来の高水準IR** (配列/テンソル/ルーツ最適化を多段で)。catalog注意どおり Lang 仕様の代替ではない |
| 導入コスト | **重い**: C++ + TableGen/ODS + ビルド (LLVM 依存)。部分利用 (mlir-c only) なら軽減可能 |
| 学習曲線 | 急 (Ops/Interfaces/Patterns/Conversion の独特な语彙)。lang 仕様が固まるまで投入は不合理 |
| 安定性 | C++ API は流動的。bitcode は versioning 機構あり |
| 代替 | 直接 LLVM IR (L2-02)、Lang 独自 multi-level IR (L2-03-W の mlirmini が教材実装) |
| リスク | LLVM 基盤の重畳、ビルド时间、将来仕様変更、MLIR 経験者の不在 |

## 5. 採用分類 (§5.3) と Layer 推奨

- **推奨分類: 保留 (defer)**。Lang の最適化要件が「ルーム/テンソル/多ターゲット」に達した時点で再評価。**最初から入れない** (方針 §7 に合致)。
- Layer: 現時点では Lang = AST → 独自IR → LLVM (L2-02)。MLIR はその間の**多段層オプション**として記録のみ。
- 前提条件: Lang 仕様の型システム・配列表現が確定してから。mlirmini (W) で概念を内部保持。

## 6. 一次資料

- MLIR LangRef (main, 2026-10-11 取得): https://github.com/llvm/llvm-project/blob/main/mlir/docs/LangRef.md
- 公式 docs (Traits/Interfaces/Dialects/DialectConversion/Rationale) — mlir/docs/ 配下
- ローカル clone (sparse) は mlir を含まず。深掘り時に sparse 拡大 or web 参照。

## 7. 既知の制限

- ソース未読み (sparse 外)。構成記述は公式 docs の事実 + 公開知識。数値主張なし。
