# Starail

Rust製JSエンジン + Go製HostのJS/TSランタイム (作業中)。旧名 Bang!。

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
wsl -- bash projects/software/bang-runtime/scripts/test.sh     # Rust側テスト (cargo test)
wsl -- bash projects/software/bang-runtime/scripts/e2e.sh       # Rust/Go 両経路のE2E一致検証
wsl -- bash projects/software/bang-runtime/scripts/spec.sh      # ローカル回帰スイート (tests/local)
wsl -- bash projects/software/bang-runtime/scripts/test262.sh   # Test262 (~/test262 を使用)
wsl -- bash projects/software/bang-runtime/scripts/arm64-check.sh   # RPi4 (aarch64) 向けビルド確認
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

## 実装状況 (2026/10/29, 8A 完了後)

- 構文: 変数宣言/代入(識別子・プロパティ・添字)/ブロック/if-else/while/for/for-in/for-of/switch/break/continue/throw/try-catch/関数宣言/関数式/アロー/return
- 式: 数値/文字列/bool/null/識別子/二項演算(算術・比較・===)/論理演算(&& || ??)/任意チェーン(?. ?())/単項(! - typeof)/三項/配列リテラル/オブジェクトリテラル/テンプレートリテラル/プロパティ・添字アクセス/呼出
- TypeScript: 型注釈・interface・type alias・`as`・`satisfies`・非NULL・ジェネリク呼出を消去、`enum` は自動採番+逆引きでオブジェクトへ展開して実行 (`bang run x.ts`)
- 実行系: 値スタック+フレームスタックVM、レキシカルスコープ(クロージャ)、再帰、例外伝播、Mark-Sweep GC (アロケーション閾値で自動回収・循環参照対応)
- 可観測性: `run_file --dump-bc <file>` でバイトコード列を出力可能
- 組み込み: console.log / Math (abs・floor・ceil・round・sqrt・min・max・pow) / Array (length・push・pop・join・indexOf・includes) / String (length・toUpperCase・toLowerCase・indexOf・slice・charAt・includes・trim・split)
- Host ABI: `host.call(module, operation, args)`。console.log を実装
- ES modules (最小): `import { a as b }` / `import d` / `import * as ns` / `import 'm'`、`export const/function/class` / `export { a as b }` / `export default` / `export { a } from 'm'` / `export * from 'm'` / `export * as ns from 'm'`。Rust 側で `Vm::register_module("specifier", source)` してから `run_source` すると import が解決される。各 module は1度だけ評価され、トップレベル束縛は他 module へ漏れない。動的 `import(spec)` は module namespace で解決される Promise を返し (`await import(...)` / `.then(...)` で利用可)、`import.meta.url` は登録 specifier を返す (実ファイル URL ではない)。制限は `agents/docs/dynamic-import-limits.md` を参照。
- CLI: `bang run <file.js|file.ts>` (Go cgo → Rust staticlib)
- テスト: `cargo test`、`scripts/spec.sh`、`scripts/e2e.sh`、`scripts/test262.sh` (assert/sta harness内蔵・`--test262` モード)、`scripts/arm64-check.sh`
- 未実装は明示エラー (黙って無視しない)

## 注意点

- Go(cgo) は Rust静的libの差分をキャッシュから検知しないことがあるため、`scripts/e2e.sh` は `go build -a` でフルリビルドしている。
- 存在しないオブジェクトプロパティへのアクセスはJS仕様どおり `undefined` (例外にしない)。識別子の未定義は `Err`。
