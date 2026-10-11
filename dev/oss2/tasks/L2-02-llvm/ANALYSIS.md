# L2-02 R LLVM (解析・リバースエンジニアリング・評価)

- 実施日: 2026-10-11 (utc+9)
- 対象: https://github.com/llvm/llvm-project @ `f0c668396e878e31327d0daca14aa408dd648b02` (main shallow, 2026-10-10 取得)
- 方法: ローカル sparse clone の構造調査 (対象: `llvm/lib/IR`, `llvm/lib/Analysis`, `llvm/lib/Transforms/Utils`, `llvm/include/llvm/IR` (159ヘッダ), `llvm/docs`)。CodeGen/ExecutionEngine/clang/mlir は sparse 対象外のため `llvm/docs` + 公開知識で補完 (明記)。ビルド・ベンチは未実施。
- 結果サマリ: IR 層 (~130ファイル) と解析層 (~150ファイル) が粘土板。新 PM (PassManager/PassInstrumentation) が基軸。Lang には「IR生成+最適化+JIT/AOT の各層を部分的に採用」が現実的。

---

## 1. 全体構成 (sparse 内の事実 / 外は公開知識)

```
llvm-project/ (巨大 monorepo)
├── llvm/            コンパイラ基盤 (本タスクの対象)
│   ├── lib/IR            IR の中核 (~130 cpp)
│   ├── lib/Analysis      ~150 の解析 Pass/Analysis
│   ├── lib/Transforms/   最適化 (Utils=共通部 with Mem2Reg/SSAUpdater/Local/SimplifyCFG…)
│   ├── lib/CodeGen       SelectionDAG/GlobalISel/RegAlloc (sparse 外: 公開知識)
│   ├── lib/ExecutionEngine ORC v2 JIT/MCJIT (sparse 外: 公開知識)
│   ├── include/llvm/IR   公開ヘッダ 159 件
│   ├── include/llvm-c/   C API (安定ABI層) (sparse 外: 公開知識)
│   └── docs/             tutorial (Kaleidoscope), GlobalISel, CommandGuide 等
├── clang/           C/C++ フロントエンド (Lang とは無関係に利用可)
├── mlir/            多段IR (L2-03 で別途評価)
└── lld/             リンカ
```

データフロー (Lang バックエンドとして使う場合):

```
Lang AST --[LLVM-C or C++ API]--> Module (Function/BasicBlock/Instruction)
Module --[Verifier]--> 検証
Module --[PassBuilder: O0-O3 pipeline]--> PassManager --> 解析 (Analysis) --> 最適化
最適化 Module --[CodeGen: SDAG/GlobalISel]--> MC (MachineInstr) --[AsmPrinter]--> .s/.o
      or --[ORCv2 JIT]--> 実行可能関数ポインタ
```

## 2. 中核 (RE、sparse 内の事実)

1. **IR データモデル** (`Value.cpp`/`Type.cpp`/`Use.cpp`/`User.cpp`/`Constants.cpp`): Value を中心に Use (def-use リスト)・User・Type・Constant。SSA は Value の単一定義 + Use の追跡で表現。`LLVMContext` が型・定数の一意性の所有者 (`LLVMContextImpl.h`)。
2. **構築支援** `IRBuilder.cpp` (命令挿入)、`AsmWriter.cpp` (`.ll` テキスト入出力)、`Verifier.cpp` (構造検証: 型・terminator・SSA不変式)。
3. **Dominance/Cycle**: `Dominators.cpp`, `CycleInfo.cpp` (解析とmany pass の基盤)。
4. **PassManager (新PM)** `PassManager.cpp` + `PassInstrumentation.cpp` + `PassRegistry.cpp`: 解析の結果をキャッシュしつつ pass pipeline を adaptor (Function/Loop/CGSCC/Module) で合成。Legacy PM も併存 (`LegacyPassManager.cpp`)。
5. **代表的最適化部品** (Transforms/Utils): `Mem2Reg.cpp`/`PromoteMemoryToRegister.cpp` (alloca→SSA)、`SSAUpdater.cpp` (PHI 挿入の汎用化)、`Local.cpp` (ローカル簡約)、`SimplifyCFG.cpp`, `LoopUtils.cpp`/`LoopUnroll*.cpp`, `ValueMapper.cpp` (clone/インライン部品)、`InlineFunction.cpp`。
6. **解析層** (Analysis): `AliasAnalysis` 群、`ScalarEvolution.cpp` (帰納変数)、`LoopInfo.cpp`/`MemorySSA.cpp`/`LazyCallGraph.cpp`/`InlineCost.cpp`/`TargetTransformInfo.cpp` — コストモデルとエイリアス情報が最適化品質を支配。

## 3. 公開 API / 埋め込み (事実+公開知識)

| 面 | 内容 | 安定性 |
|---|---|---|
| C++ API (`include/llvm/IR` 159ヘッダ) | Module/IRBuilder/PassBuilder/Verifier 等 | minor で破壊的変更ありうる |
| C API (`llvm-c/`) | 言語非依存の安定ラッパ | "stable C API" を謳う |
| ORCv2 (ExecutionEngine) | JIT (Kaleidoscope tutorial が最小導線) |API 変更歴あり |
| Kaleidoscope tutorial (`docs/tutorial`) | AST→IR→JIT の最小例 | 入門の一次資料 |

## 4. 評価 (LunaLabs 視点)

| 評価軸 | 所見 | 根拠 |
|---|---|---|
| 適用層 | (a) IR生成のみ (Lang→LLVM IR テキスト/API)、(b) IR+最適化 (PassBuilder O0-O3)、(c) JIT (ORCv2)、(d) AOT (clang/lld 経由)。**Lang のパーサ/型システムの代替ではない** (catalog 注意) | 上記層分離 |
| ビルド規模 | 巨大。full build は公式 docs でも数時間級。**X86 のみ + Release + shared libs + 最小 target で大幅縮小可能** (本調査は未実測 — 採用時に実測) | 公式ビルドドキュメント (公開知識) |
| ABI/API | C++ API は流動的。C API は安定寄り。バージョン追従コストは中〜高 | 159 ヘッダの規模感 + 公開知識 |
| ライセンス | **Apache-2.0 WITH LLVM Exceptions** (LICENSE.TXT で確認)。static link 時のソース公開義務を例外が緩和 | LICENSE.TXT 原本 |
| 代替 | Cranelift (軽量・Rust, L2-04 で評価)、MLIR (多段IR, L2-03)、独自 backend (llvmmini が教材実装) | — |
| リスク | ビルド/ディスク/時間、C++ API 破壊的変更、巨大成果物、MLIR 併用時の二重管理 | — |

## 5. 採用分類 (§5.3) と Layer 推奨

- **推奨分類: 採用 (依存) + ラッパー**。Lang 側は「IR 生成層だけ自前 (llvmmini 的) → 最適化/JIT/AOT を LLVM に委譲」するラッパー境界が明確。
- **Layer 推奨**: 当初は **(b) IR+最適化** と **(c) JIT** のみ。(d) AOT (clang) は将来判断。MLIR は必要になるまで採用しない (L2-03 参照)。
- 採用時の義務: ライセンス notice (Apache-2.0 w/ exception の表示)、バージョン pin、ビルド構成の再現手順化。

## 6. 一次資料

- clone: agents/temp/oss2/clones/llvm-project @ f0c6683 (2026-10-10)。sparse: llvm/lib/{IR,Analysis,Transforms/Utils}, llvm/include/llvm/IR, llvm/docs
- `llvm/LICENSE.TXT` (Apache-2.0 w/ LLVM Exceptions)、`llvm/docs/tutorial` (Kaleidoscope)
- 注: バージョン番号は sparse 外の cmake 定義のため未取得。採用時に正式リリース番号を確認すること。

## 7. 既知の制限

- 数値主張 (ビルド時間・サイズ・性能) はすべて未実測。実測は採用判断タスクで実施。
- CodeGen/ORC 部は docs + 公開知識ベース。sparse 拡大で裏取り可能。
