# L2-04 R Cranelift (解析・リバースエンジニアリング・評価)

- 実施日: 2026-10-11 (utc+9)
- 対象: https://github.com/bytecodealliance/wasmtime (tree/main/cranelift) @ `2ccff02c1ff8298984d079cd663fa618f8684185` (cranelift-frontend 0.138.0-dev, 2026-10-11 sparse clone)
- 方法: ローカル sparse clone (`sparse-checkout set cranelift`) の構造調査 + 公式 docs (`docs/ir.md`, `docs/compare-llvm.md`, `docs/isle-integration.md` の存在確認)。ベンチ未実施。
- 結果サマリ: wasmtime repo 内の独立したコード基盤 (~220k LOC Rust, ISLE DSL 44ファイル)。CLIF IR→legalize→ISLE lowering→regalloc→binemit の多段。Lang の JIT/AOT 候補として軽量〜中量。

---

## 1. 全体構成 (sparse 内の事実)

```
wasmtime/ (wasm runtime monorepo)
└── cranelift/           コード生成基盤 (~220k LOC Rust)
    ├── codegen/         中核: src/{ir, isa, machinst, binemit, egraph, opts, verifier, dominator_tree, spec, ctxhash...}
    ├── frontend/        CLIF IR ビルダー API (FunctionBuilder/Signature/Variable)
    ├── isle/            ISLE DSL (ルールベース lowering の言語) + 生成
    ├── reader/          CLIF テキスト読み取り (cranelift tools)
    ├── native/          オブジェクトファイル出力 (AOT 用)
    ├── object/          .o 生成
    ├── jit/             cranelift-jit (関数ポインタ化)
    ├── assembler-x64/   単一命令のバイト列符号化
    ├── entity/, bforest/, bitset/, control/, media/  補助データ構造
    ├── interpreter/     CLIF のインタプリタ (テスト/デバッグ)
    ├── serde/           IR の直列化
    ├── filetests/       runtests 文化
    └── docs/            ir.md / compare-llvm.md / isle-integration.md 等
```

データフロー (Lang 用途):

```
Lang AST --[cranelift-frontend FunctionBuilder]--> CLIF Module (SSA, ebb+block params)
  --[verifier]--> [legalize (multi-dest 解消, type legalization)]
  --[ISLE rules lowering]--> VCode (MachineInstr, virtual regs)
  --[regalloc (backtracking)]--> 実レジスタ割当 + spill
  --[binemit]--> machine code --[jit]--> fn ポインタ / [native/object]--> .o -> リンク
```

## 2. 中核 (RE)

1. **CLIF IR** (`codegen/src/ir`): 値・型 (i32/i64/f32/f64/vector/reference)・block (ebb)・**block params** (PHI 不要)・命令・Signature/immediates。上流により IR 設計理由が `docs/ir.md` に明文化。
2. **legalize** (`codegen/src/isa`): target 非依存 → 依存段階の前処理。型・複数結果の正規化。
3. **ISLE lowering** (`.isle` 44ファイル): 関係性ルール (`rule`/`extractor`/`extern`) で CLIF→MachInst を宣言的 descents。生成コード (`srcgen`) と連携。
4. **regalloc** (`machinst` 配下): backtracking allocator、live range 解析、spill/reload、move resolution。
5. **opts** (`codegen/src/opts`, `egraph`): 簡約系最適化 (egraph ベースの一部)。
6. **binemit/assembler**: 命令のバイト列化 (`assembler-x64`) と relocation/slice 管理。

## 3. 公開 API

| 面 | 内容 | 安定性 |
|---|---|---|
| frontend crate | FunctionBuilder/Signature/Variable/Function | semver (0.138.0-dev)。pass-1b 的な API 変更あり (リリースノート参照) |
| module crate | Module/JITModule/ObjectModule | 中程度安定 |
| jit crate | JITBuilder + finalized functions | 中程度 |
| reader + cranelift-tools | `clif-util` (compile/disasm) | CLI として検証に有用 |
| doc | `docs/compare-llvm.md` に LLVM との設計比較 | 一次資料 |

## 4. 評価 (LunaLabs 視点)

| 評価軸 | 所見 | 根拠 |
|---|---|---|
| 適用層 | Lang の (a) CLIF 生成 + cranelift-jit、(b) object emit + lld リンク。**Lang パーサ/型の代替ではない** | crate 分割 |
| 規模 | 中量 (~220k LOC) だが crate 分割が明快。**frontend+module+jit+codegen のみで利用可** (reader/filetests 不要) | sparse 構成 |
| target | x86-64/aarch64 (RPi と整合) を含む | assembler-x64, aarch64 部 |
| API安定性 | -dev ナンバリング。WebAssembly 系の破壊的変更を許容する運用。Lang が追随するコスト中 | 0.138.0-dev |
| ライセンス | **Apache-2.0** (wasmtime repo 標準; license ファイル確認は SECURITY.md 側) | 公開知識+repo |
| 代替 | LLVM (重い)、独自 backend (L2-04-W の cranemin が教材実装)、dynasm | — |
| リスク | API 変更追従、regalloc/isel の上流複雑性、Wasmtime 枯渇リスク (Bytecode Alliance は活発) | 公開知識 |

## 5. 採用分類 (§5.3) と Layer 推奨

- **推奨分類: 採用候補 (依存) + ラッパー**。Lang 側は「CLIF 生成層だけ自前 (cranemin 的) → コード生成/JIT/AOT を Cranelift に委譲」。
- **Layer 推奨**: LLVM (L2-02) と Cranelift は**比較して選定**。Lang の要件が「Rust製・中量・JIT/AOT 両方」なら Cranelift 優先、「最大最適化・エコシステム」なら LLVM。**両取りはしない** (方針)。
- 前提: 採用時に verifiable version pin + API 変更ウォッチ。

## 6. 一次資料

- clone: agents/temp/oss2/clones/wasmtime @ 2ccff02c (cranelift/ sparse, 2026-10-11)
- 公式 docs (clone 内): `cranelift/docs/ir.md`, `cranelift/docs/compare-llvm.md`, `cranelift/docs/isle-integration.md`
- wasmtime CHANGELOG / release notes (API 変更歴)

## 7. 既知の制限

- ベンチ・ビルド未実施 (Lang が CLIF を吐く想定のprobeは別タスク)。
- regalloc/isel の内部詳細は spec ファイル名と docs ベース。深掘り時に `codegen/src/isa/x64/lower.isle` 等を精査。
