# Bang!

Rust製JSエンジン + Go製HostのJS/TSランタイム (作業中)。

## 構成

```text
projects/software/runtime/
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
wsl -- bash projects/software/runtime/scripts/test.sh     # Rust側テスト (cargo test)
wsl -- bash projects/software/runtime/scripts/e2e.sh       # Rust/Go 両経路のE2E一致検証
wsl -- bash projects/software/runtime/scripts/spec.sh      # ローカル回帰スイート (tests/local)
wsl -- bash projects/software/runtime/scripts/test262.sh   # Test262 (~/test262 を使用)
wsl -- bash projects/software/runtime/scripts/arm64-check.sh   # RPi4 (aarch64) 向けビルド確認
```

Test262 のチェックアウト (初回のみ・clone はユーザー承認で実施):

```bash
git clone --depth 1 https://github.com/tc39/test262.git ~/test262
```

`bang` の使い方:

```bash
cd projects/software/runtime/go/bang-host
./bang run ../../examples/hello.js
```

## 実装状況 (2026/10/06)

- 構文: 変数宣言/代入(識別子・プロパティ・添字)/ブロック/if-else/while/for/for-in/for-of/switch/break/continue/throw/try-catch/関数宣言/関数式/アロー/return
- 式: 数値/文字列/bool/null/識別子/二項演算(算術・比較・===)/論理演算(&& || ??)/任意チェーン(?. ?())/単項(! - typeof)/三項/配列リテラル/オブジェクトリテラル/テンプレートリテラル/プロパティ・添字アクセス/呼出
- TypeScript: 型注釈・interface・type alias・`as`・`satisfies`・非NULL・ジェネリク呼出を消去、`enum` は自動採番+逆引きでオブジェクトへ展開して実行 (`bang run x.ts`)
- 実行系: 値スタック+フレームスタックVM、レキシカルスコープ(クロージャ)、再帰、例外伝播、Mark-Sweep GC (アロケーション閾値で自動回収・循環参照対応)
- 可観測性: `run_file --dump-bc <file>` でバイトコード列を出力可能
- 組み込み: console.log / Math (abs・floor・ceil・round・sqrt・min・max・pow) / Array (length・push・pop・join・indexOf・includes) / String (length・toUpperCase・toLowerCase・indexOf・slice・charAt・includes・trim・split) / process (argv・env・exit) / fs (readFile・writeFile) / fetch
- Host ABI: `host.call(module, operation, args)`。Goが console/fs/process/http を実装し、Rustは `bang_set_host` で bridge を注入する (bridge.c)
- CLI: `bang run <file.js|file.ts>` (Go cgo → Rust staticlib → Go Host へ逆コール)
- テスト: `cargo test` (76件)、`scripts/spec.sh`、`scripts/e2e.sh`、`scripts/test262.sh`、`scripts/arm64-check.sh`
- 未実装は明示エラー (黙って無視しない)

## 注意点

- Go(cgo) は Rust静的libの差分をキャッシュから検知しないことがあるため、`scripts/e2e.sh` は `go build -a` でフルリビルドしている。
- 存在しないオブジェクトプロパティへのアクセスはJS仕様どおり `undefined` (例外にしない)。識別子の未定義は `Err`。
