# L2-02 S LLVM セキュリティ監査

- 実施日: 2026-10-11 (utc+9)
- 対象: https://github.com/llvm/llvm-project @ `f0c668396e878e31327d0daca14aa408dd648b02` (sparse: IR/Analysis/Transforms/Utils + docs)
- 方法: (1) LICENSE.TXT/SECURITY.md 確認 (2) 公式 advisories・transparency report・CVE tracker 調査 (3) sparse 範囲の grep SAST (件数ベース)。**外部スキャン・負荷なし**。

## 1. ライセンス検証 (事実)

- `LICENSE.TXT`: **Apache License v2.0 with LLVM Exceptions** (static link 時のソース公開义务を例外が緩和)。
- 公式 `SECURITY.md` の明文化: **"Many of LLVM's tools are explicitly not considered to be hardened against malicious input."** — 採用時の最重要前提。
- `third-party/` は sparse 対象外 (未確認)。採用時に同梱依存 (zlib/zstd 等) を確認すること。

## 2. 公式・公開アドバイザリ (調査結果)

| ID | 内容 | 出处・状態 |
|---|---|---|
| GHSA-3fq9-qcq4-8jjr (CVE-2025-30066) | RockstarGames/llvm-project フォークに起因するサプライチェーン問題 (upstream commit 6616acd80cd91 で修正) | LLVM transparency report |
| GHSA-hrx2-grgx-9vhg | clang-linker-wrapper.exe へのバイナリ注入 | 協調開示 (transparency report) |
| GHSA-wh65-j229-6wfp | CMSE secure state がスタックからFPレジスタへ漏洩 | 協調開示 |
| CVE-2025-66442 / CVE-2026-23519 | **最適化が constant-time を破壊** (select-optimize, thumbv6m/RISC-V)。cmov crate/Mbed TLS のタイミングOracle | 外部研究・ベンダ勧告 |
| CVE-2026-13573 | ValueSymbolTable.cpp StringMap::insert の stack overflow 主張 | 第三者在来 (VulDB 経由)。**LLVM は「文書化されたsecurity scope外」と反論。成立不確実** |
| CVE-2026-13574 | IntrinsicInst.cpp GCRelocateInst::getBasePtr heap overflow 主張 (bitcode 読込) | 第三者在来。Debian は unimportant 判定・未修正 |
| CVE-2022-25883/3517 (GHSA-g72r-487m-m6hh) | mlir/utils/vscode/package-lock.json の古い依存 | 修正済 (PR 144479) |

**公式 position**: llvm-project の GitHub Security タブに published advisory は現状なし。ツールの crash/overread は Issue 扱い。

## 3. 脅威モデル (推測・設計根拠あり)

| 攻撃者制御入力 | 経路 | リスク |
|---|---|---|
| `.ll` / `.bc` ファイル | Lang が LLVM に渡すIR・最適化・JIT | **公式が非hardening宣言**。悪意あるIRでのクラッシュ/異常最適化。第三者在来CVE (13573/13574) はこの領域の主張 |
| JIT 対象モジュール | ORCv2 | 生成コードの W^X、ページ権限 |
| 最適化の副作用 | O0-O3 pipeline | **サイドチャネル**: constant-time 破壊 (暗号実装を Lang で書く場合の重大懸念) |
| 依存・フォード | third-party, 上流変更 | サプライチェーン (CVE-2025-30065/30066 系) |

## 4. ローカル静的検査 (事実・限界付き)

- `llvm/lib/IR` (91 cpp): memcpy/malloc/alloca 44 件、`include/llvm/IR`: reinterpret_cast 45 件。**件数≠脆弱性**。LLVM は生ポインタ多用のC++のため Rust 的な unsafe 監査は適用不可。
- 所見 (重大度):

| ID | 重大度 | 所見 | 根拠 |
|---|---|---|---|
| LL-01 | **High (運用条件付)** | 非信頼 `.ll/.bc` をLLVMに处理させると公式非hardening | SECURITY.md |
| LL-02 | Medium | 最適化による constant-time 破壊 (暗号・秘密分岐を Lang で書く場合) | CVE-2025-66442/23519 |
| LL-03 | Low | 第三者在来CVE の主張 (成立不確実・LLVM反論) | CVE-2026-13573/13574 |
| LL-04 | Low | sparse 外 third-party 同梱の未確認 | 調査限界 |
| LL-05 | Info | clang-linker-wrapper 等周辺バイナリの注入履歴 | GHSA-hrx2-grgx-9vhg |

## 5. 緩和案

- LL-01: 非信頼IRは**隔離プロセス+タイムアウト+リソース上限**で处理。または Lang 側は信頼済みASTからのみIR生成し、外部IR入力は受けない。
- LL-02: 暗号/秘密分岐は Lang 側で `black_box` 相当の opacity を提供、または生成 asm の監査。生成物確認 (objdump) をCI化。
- LL-03/04: 採用時に正式リリース版を pin、上流 security ポリシー (transparency report) を定期購読。
- LL-05: lld/linker-wrapper の利用時はバージョン pin、バイナリ検証。

## 6. 受け入れ条件の証拠

- [x] ライセンス: LICENSE.TXT 原本 (Apache-2.0 w/ LLVM Exceptions)。
- [x] 既知脆弱性: 公式 security ページ (advisory なし) + transparency report + CVE tracker。事実/主張/不確実を分離。
- [x] SAST: grep ベース件数 (手法の限界を明記)。semgrep 未使用 (C++大規模のため grep 採用)。
- [x] 脅威モデル・重大度付き所見・緩和案あり。
