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
wsl -- bash dev/runtime/scripts/test.sh     # Rust側テスト (cargo test)
wsl -- bash dev/runtime/scripts/e2e.sh       # Rust/Go 両経路のE2E一致検証
wsl -- bash dev/runtime/scripts/spec.sh      # ローカル回帰スイート (tests/local)
TEST262_DIR=~/test262 wsl -- bash dev/runtime/scripts/test262.sh   # Test262 (導入準備済み)
```

`bang` の使い方:

```bash
cd dev/runtime/go/bang-host
./bang run ../../examples/hello.js
```

## 実装状況 (2026/10/06)

- 構文: 変数宣言/代入(識別子・プロパティ・添字)/ブロック/if-else/while/for/for-in/switch/break/continue/throw/try-catch/関数宣言/関数式/アロー/return
- 式: 数値/文字列/bool/null/識別子/二項演算(算術・比較・===)/論理演算(短絡)/単項(! - typeof)/配列リテラル/オブジェクトリテラル/テンプレートリテラル/プロパティ・添字アクセス/呼出
- 実行系: 値スタック+フレームスタックVM、レキシカルスコープ(クロージャ)、再帰、例外伝播、Mark-Sweep GC
- 組み込み: console.log / Math (abs・floor・ceil・round・sqrt・min・max・pow) / Array (length・push・pop・join・indexOf・includes) / String (length・toUpperCase・toLowerCase・indexOf・slice・charAt・includes・trim・split)
- Host ABI: `host.call(module, operation, args)`。console.log を実装
- CLI: `bang run <file.js>` (Go cgo → Rust staticlib)
- テスト: `cargo test`、`scripts/spec.sh` (ローカル回帰)、`scripts/e2e.sh` (両経路一致)、`scripts/test262.sh` (導入準備済み)
- 未実装は明示エラー (黙って無視しない)
