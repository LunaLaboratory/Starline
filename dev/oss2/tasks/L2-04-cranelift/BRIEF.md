# Task: L2-04 Cranelift — 解析・RE・評価 / セキュリティ / クリーンルームリライト

## 共通情報

- OSS: Cranelift (コード生成基盤) — https://github.com/bytecodealliance/wasmtime/tree/main/cranelift
- clone先: `agents/temp/oss2/clones/wasmtime` (未cloneなら `git clone --depth 1 --filter=blob:none --sparse <url>` + `sparse-checkout set cranelift`)。cranelift は wasmtime repo の一部 (standalone 利用も upstream が明示)。
- catalog記載の用途候補: Lang のコンパイル/JIT方式を比較する候補
- 共通規則: `projects/software/oss2/BRIEF-COMMON.md` を必読。

## ファセット R — 解析・リバースエンジニアリング・評価 → `ANALYSIS.md`

作業範囲:
1. 全体構成: cranelift/{codegen (ISLE rules, MachInst, lowering), frontend (IR 構築), isle, reader (wasm/object), native (objファイル出力)}。
2. 中核: CLIF IR の構造 (func/sig/block/inst/SSA, ebb の block params)、lowering フロー (legalize → lowering (ISLE) → regalloc (backtracking/lithium) → emit)、VCode/レジスタ割当アルゴリズム名、最適化 pass (egraph-ish simple opts)。
3. 公开API: cranelift-frontend/cranelift-module/cranelift-jit/cranelift-object の crate 分割、simplejit 例、CLIF テキスト (`cranelift tools compile`)。Wiggle/JIT API。
4. 評価 (LunaLabs視点): Lang への適用層 (CLIF 生成 + cranelift-jit、object emit + lld)、target 対応 x86-64/aarch64 (RPi と合わせる)、ビルド/実行速度の目安、API安定性 (semver, API 破壊の歴史)、ライセンス (Apache-2.0)、代替 (LLVM, 独自 backend, dynasm)。
5. 採用分類 (§5.3)・Layer 推奨・リスク (JIT セキュリティは S ファセットへ)。
6. 一次資料・SHA・確認日。

## ファセット S — セキュリティテスト → `SECURITY.md`

作業範囲:
1. ライセンス: cranelift/ と wasmtime repo 全体の LICENSE、同梱依存。
2. 既知脆弱性: wasmtime/Cranelift の Security Advisories・release notes (wasmtime の CVE 群: RUSTSEC、spectre 関係の緩和、回帰修正)。公式ソースのみ。
3. 脅威モデル: 攻撃者制御入力 = CLIF テキスト・wasm モジュール (これをコンパイル/JIT する場合)、JIT コードページの権限、wasm の control-flow integrity。Cranelift 単体では「信頼されたコンパイラ」前提の確認 (上流 doc)。
4. SAST: `cranelift/codegen/src/isle` 生成物・`cranelift/codegen/src/machinst`・regalloc を grep/semgrep で検査。deep recursion・巨大vec確保・unsafe。clone なければ Web 参照。
5. 重大度付き所見・緩和案 (JIT 利用時の W^X、リモート CLIF を信頼しない運用)。

## ファセット W — クリーンルームリライト → `rewrite/`

成果物: Rust crate「cranemin」。上流参照可・コピー禁止。

スコープ (小さな x86-64 代码生成 backend):
1. 入力: 玩具言語 AST (`let x = (1+2)*3; function fib(n){...}` 程度) → 3番地 SSA。
2. 命令選択: 単純な AST-walk 型 selection (pattern match で add/sub/mul/cmp/store/load を選択)。
3. 简単 linear-scan regalloc: 16本の callee-saved/scratch 中の割当、spill スタック (rbp 相対)。
4. 生成物: GNU as 互換テキスト `.s` (AT&T) を stdout/ファイルへ。アセンブル・実行は任意 (WSL に gcc があれば `as`/`ld` で辿り、結果を記録)。
5. 最適化: peephole (mov r,r 除去、add $0 除去) テスト。
6. tests: 単発関数のレジスタ割当正当性 (spill 発生ケース含む)、peephole、AST→SSA と SSA の round-trip、辿可能なら E2E (`fib(10)=55` 等)。E2E 不可なら理由明記。

非目標: ISLE, backtracking regalloc, wasm frontend, tail call, SIMD, 多target, JIT (メモリ権限)= 上流の本質機能は残しつつ「教育用的小backend」 に限定。

受け入れ: WSL `cargo test` パス、README/SPEC/LICENSE/DESIGN-NOTES/src/tests。

## 依存関係

INDEPENDENT。
