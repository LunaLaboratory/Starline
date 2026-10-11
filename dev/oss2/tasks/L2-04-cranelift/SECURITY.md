# L2-04 S Cranelift/wasmtime セキュリティ監査

- 実施日: 2026-10-11 (utc+9)
- 対象: https://github.com/bytecodealliance/wasmtime (cranelift/) @ `2ccff02c1ff8298984d079cd663fa618f8684185` (sparse: cranelift)
- 方法: (1) LICENSE/SECURITY.md 確認 (2) wasmtime/Cranelift の公式 advisory・RUSTSEC・Bytecode Alliance blog 調査 (3) sparse 範囲の unsafe grep。**外部スキャン・負荷なし**。

## 1. ライセンス検証 (事実)

- repo root に **LICENSE (Apache-2.0, MIT のデュアル)** — wasmtime 標準 (root/LICENSE 確認。cranelift/ 配下にもライセンスヘッダ規約)。
- 公式ポリシー: Bytecode Alliance security policy + "what is considered a security vulnerability" ドキュメント (SECURITY.md が参照)。

## 2. 既知脆弱性 (調査結果)

| ID | 内容 | 重大度 |
|---|---|---|
| GHSA-jhxm-h53p-jm7w (CVE-2026-34971) | Cranelift: guest heap access の miscompile → aarch64 sandbox escape | Critical 9.0 |
| GHSA-qqfj-4vcm-26hv | Cranelift の2026-04 batch issue | (advisory 参照) |
| RUSTSEC-2026-0087 | `f64x2.splat` on Cranelift x86-64: segfault / unused OOB load | High |
| CVE-2026-24116 | `f64.copysign` が8byte 過剰 load (x86-64 AVX) | High |
| GHSA-hpqh-2wqx-7qp5 | pooling allocator の OOB (既定6GiBでmasked) | Critical (条件付) |
| GHSA-xx5w-cvp6-jv83 (CVE-2026-34987) | Winch backend の sandbox escape (Cranelift ではない) | Critical 9.0 |
| GHSA-j366-h8gg-77pm | wasmtime-wasi 依存 (RUSTSEC) | 要追跡 |

公式の是正措置: Miri (unsafe の検証)・cargo vet・継続fuzzing・Spectre mitigation・**Cranelift codegen は formal verification 対象** (Bytecode Alliance blog, 2026-04-09)。

## 3. 脅威モデル (推測・設計根拠あり)

| 攻撃者制御入力 | 経路 | リスク |
|---|---|---|
| **信頼された Lang IR** (CLIF を Lang が生成) | cranelift-jit / object | miscompile class (上記 CVE は wasm 由来。Lang IR 起因の同種バグも理論上あり)。ただし**入力は信頼済み** |
| 非信頼 IR (もし将来、外部CLIF入力を作るなら) | cranelift compile | wasm と同等のサンドボックスモデルが必要。現状の方針は非推奨 |
| JIT ページ | cranelift-jit | W^X・ページ権限 (上流は対応。埋め込み側の責任も大) |
| 上流変更 | 0.138.0-dev | API 変更追随の運用ミス |

## 4. ローカル静的検査 (事実・限界付き)

- `cranelift/codegen/src/*.rs` の `unsafe` は **5件のみ** (Rust の judicious unsafe + Miri 運用と整合)。C 実装なし。
- 限界: fuzz 結果・Miri は未実行 (上流 CI に依存)。CLIF reader (`cranelift/reader`) は sparse に含まれるが精査余地あり。

## 5. 所見 (重大度付き)

| ID | 重大度 | 所見 | 緩和案 |
|---|---|---|---|
| CL-01 | High | **miscompile/sandbox 逃がし class の CVE が複数 (2026 batch)**。Lang の JIT 生成コードのcorrectness/security に直結 | version pin + 上流 security RSS/購読。生成コードの自前sysyha検証 (cranelift interpreter 併用) |
| CL-02 | Medium | JIT ページ権限 (W^X) | cranelift-jit の既定に依存しつつ、埋め込み側で検証 |
| CL-03 | Medium | 依存 (wasmtime 併用時) の advisory 追従 | wasmtime 非依存利用 (cranelift crates のみ) を原則化 |
| CL-04 | Low | 0.138.0-dev の API 変更 | pin + 変更ウォッチ |
| CL-05 | Info | 上流の検証文化は強い (Miri/vet/fuzz/formal) | 安心材料。ただし Lang 側の回帰テストは別途必要 |

## 6. 受け入れ条件の証拠

- [x] ライセンス: repo root LICENSE (Apache-2.0/MIT デュアル)。
- [x] 既知脆弱性: 2026-04 batch (Cranelift 2件)・RUSTSEC-2026-0087・CVE-2026-24116 等を一次ソース (Bytecode Alliance blog, RUSTSEC, GHSA) で確認。
- [x] SAST: unsafe grep (5件) + 方法の限界明記。
- [x] 脅威モデル・重大度・緩和案あり。未確認懸念は分離。
