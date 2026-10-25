# Task: L2-02 LLVM — 解析・RE・評価 / セキュリティ / クリーンルームリライト

## 共通情報

- OSS: LLVM (コンパイラ基盤、最適化、コード生成) — https://github.com/llvm/llvm-project
- clone先: `agents/temp/oss2/clones/llvm-project` (未clone。**sparse checkout を強く推奨**: `git clone --depth 1 --filter=blob:none --sparse <url>` → `git sparse-checkout set llvm/lib/IR llvm/include/llvm/IR llvm/lib/Analysis llvm/lib/Transforms/Utils llvm/docs`)
- catalog記載の用途候補: Lang のバックエンド候補の調査
- 重要 (catalog注意): Lang 独自言語仕様の代替として扱わない。構文解析・IR・最適化・コード生成・エディター連携の層を分けて評価。
- 共通規則: `projects/software/oss2/BRIEF-COMMON.md` を必読。

## ファセット R — 解析・リバースエンジニアリング・評価 → `ANALYSIS.md`

作業範囲:
1. 全体構成: llvm-project のサブプロジェクト関係 (llvm/clang/mlir/lld)、Lang に関係する層の地図。
2. 中核: LLVM IR (SSA, Use/Def, Value/Type hierarchy)、PassManager (new PM: PassBuilder/optimization pipeline)、CodeGen  pipeline (SelectionDAG/GlobalISel, 最適化 levels)、Verifier の役割。
3. 公开API/埋め込み: LLVM C API、LLVM-C の安定性、ORC v2 JIT API、Kaleidoscope tutorial が示す最小導線。
4. 評価 (LunaLabs視点): Lang への適用層 (IRを吐くのみ / JIT / AOT、どのAPIを叩くか)、ビルド規模・所要時間・ディスク (実測または公式発表 cmake 設定: X86 target only, Release, shared libs)、ABI/バージョン安定性、ライセンス (Apache-2.0 WITH LLVM-exception の意味: static link 許容)、代替 (Cranelift, 独自 backend, MLIR経由)。
5. 採用分類 (§5.3) と Layer 推奨。リスク (ビルド時間、アップストラック追従、バイナリサイズ、C++ API 破壊的変更)。
6. 一次資料URL・SHA・確認日。

受け入れ: R 共通の受け入れ条件どおり。LLVM 全体の网羅は不要。Lang バックエンドとしての判断材料に集中。

## ファセット S — セキュリティテスト → `SECURITY.md`

作業範囲:
1. ライセンス検証: LICENSE.TXT (Apache-2.0 WITH LLVM-exception)、llvm/lib 配下のファイルヘッダ規約、third-party 依存 (zlib/zstd等) の同梱有無。
2. 既知脆弱性: LLVM の Security Advisories・release notes (LLVM 19/20/21 の major releases)・clang を含む既知 CVE (特に optimizer の不正最適化クラス、bitcode 入力の検証) を公式ソースから調査。
3. 脅威モデル: 攻撃者制御入力 = .ll/.bc/.mlir ファイル、JIT 対象モジュール、clang でコンパイルするソース。DoS (メモリ爆発、最適化時間爆発)、unsafe C++ (派生クラス・ポインタ)、JIT ページ権限 (W^X)。
4. SAST: sparse checkout 範囲に対して、コンパイル不要の検査 (巨大関数・unsafe/raw pointer の手動棚卸し、既知の危険パターン grep、可能なら semgrep OSS ルールを一部適用)。clone 対象が大きすぎる場合は Web 上のコード検索で代替し方法を明記。
5. 重大度付き所見・緩和案。

## ファセット W — クリーンルームリライト → `rewrite/`

成果物: Rust crate「llvmmini」。「LLVM互換を自称しない」ことが重要。上流コードは読んでよいがコピー禁止。

スコープ (Kaleidoscope 的下位互換の自作IR+最適化):
1. AST (四則・変数・if/for・関数呼出・extern) → SSA構築 (alloca+mem2reg 相当の直接SSA化で可)。
2. In-memory IR (ユーザー名付きValue/基本ブロック/PHI代わりのブロック引数、命令セット add/sub/mul/div/cmp/br/jmp/call/ret)。
3. Pass manager + 3 passes: constant folding, dead code elimination (未使用命令除去), 簡約 algebra (x+0, x*1)。
4. IR verifier subset (uses before def, terminator, block arg count)。
5. 実行系: インタプリタ (ASTとIRの両レベルで評価し一致をテスト)。
6. テキスト出力: LLVM-IR 風の `.ll` 相当テキスト emitter (互換は目指さない、読みやすさのみ)。
7. tests: 正常系・異常系 (未定義変数・型不一致・div by zero)・pass前後のIR一致・interpreter と AST-eval 一致 test。

非目標: 実際のコード生成 (x86等) — Cranelift task (L2-04) に委ねる。bitcode, JIT, clang 互換, 全LLVM API, SSA updater。

受け入れ: WSL `cargo test` パス、README/SPEC.md/LICENSE/DESIGN-NOTES.md/src/tests。コード生成はやらない (理由: L2-04 が担う)。

## 依存関係

INDEPENDENT。
