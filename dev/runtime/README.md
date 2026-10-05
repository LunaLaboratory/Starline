# Bang!

Rust製JSエンジン + Go製HostのJS/TSランタイム (作業中)。

## 構成

```text
dev/runtime/
├── language.md          アーキテクチャ (Rust=Engine / Go=Host)
├── PLAN.md              構築計画
├── SPEC.md              仕様
├── ES2022.md            ES2022対応チェックリスト
├── crates/bang-engine/  Rustエンジン (parser / compiler / vm / gc / capi)
├── go/bang-host/        Go Host CLI (`bang`)
├── examples/            実行サンプル
└── scripts/             test.sh / e2e.sh (WSLで実行)
```

## ビルドと実行 (WSL/Ubuntu)

前提: rustup (`~/.cargo/env`)、Go (`~/go120dist/go/bin`)。

```bash
wsl -- bash dev/runtime/scripts/test.sh   # Rust側テスト
wsl -- bash dev/runtime/scripts/e2e.sh     # Rust/Go 両経路のE2E一致検証
```

`bang` の使い方:

```bash
cd dev/runtime/go/bang-host
./bang run ../../examples/hello.js
```

## 実装状況 (2026/10/06)

- 構文: 変数宣言/代入(識別子・プロパティ・添字)/ブロック/if-else/while/for/for-in/switch/break/continue/関数宣言/return
- 式: 数値/文字列/bool/null/識別子/二項演算(算術・比較・===)/論理演算(短絡)/単項(! - typeof)/配列リテラル/オブジェクトリテラル/テンプレートリテラル/プロパティ・添字アクセス/呼出
- 実行系: 値スタック+フレームスタックVM、レキシカルスコープ(クロージャ)、再帰、Mark-Sweep GC
- 組み込み: console.log / Array (length・push・pop・join) / String (length・toUpperCase・toLowerCase)
- Host ABI: `host.call(module, operation, args)`。console.log を実装
- CLI: `bang run <file.js>` (Go cgo → Rust staticlib)
- テスト: `cargo test` 45件 (unit 27 + parse 14 + capi 3 + fib例 1)、`scripts/e2e.sh` で Rust/Go 両経路の一致を検証
- 未実装は明示エラー (黙って無視しない)
