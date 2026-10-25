# mlirmini — clean-room MLIR-inspired IR core (L2-03 / facet W)

- 実施日: 2026/10/11 (utc+9)
- 対象: MLIR (OSS; https://github.com/llvm/llvm-project/tree/main/mlir, https://mlir.llvm.org/) — **clean-room rewrite**
- 方法: Rust 1.99.0 / WSL Ubuntu-24.04 / `cargo test`。上流コードは一切参照・複製していない (詳細は DESIGN-NOTES.md)
- 結果サマリ: mlirmini は Arena 型の汎用 IR コア (Operation/Region/Block+args/Value/Type/Attribute)、dialect レジストリ、玩具 dialect `toycalc`、テキスト print/parse round-trip、verifier、pattern-rewrite driver (fixpoint 反復) を独自実装したもの。67 テスト全パス。

## 1. 目的 (Purpose)

MLIR の中核概念 — SSA ベースの多相的 IR、region 入れ子、dialect による拡張、generic/custom テキスト形式、検証器、benefit 駆動の書き換え — を **独自実装で再現** し、以下を検証可能にすることを目的とする:

1. **汎用 IR コア**: `Operation` (opcode 名・operands・results・attributes・regions), `Region` (graph/ssacfg), `Block` (引数付き), `Value` (id + type の軽量ハンドル), `Type`, `Attribute`
2. **dialect レジストリ + 玩具 dialect `toycalc`**: `const/add/mul/cmp/return/func` の6 op、テキスト round-trip
3. **verifier**: region 構造・op 意味論・block arg 整合・SSA 可視性 (dominance)・isolated-from-above・深さ上限
4. **pattern-rewrite driver**: benefit 順の適用、fixpoint 反復、収束報告、dead-op cleanup

## 2. 使い方 (Usage)

### ビルドとテスト (WSL, リポジトリルートから)

```bash
wsl -- bash -lc 'cd /mnt/c/Users/neko-/OneDrive/*/GitHub/Alice/projects/software/oss2/tasks/L2-03-mlir/rewrite && cargo test'
```

`*` glob は OneDrive 配下の日本語パスをコンソールに書かずに解決するためのもの (`cd` が一意に定まる)。
テスト結果 (2026/10/11 時点): **67 passed, 0 failed**

```
unittests src/lib.rs   19 passed
tests/deep_nest.rs      6 passed
tests/ir_core.rs        8 passed
tests/rewrite.rs       10 passed
tests/roundtrip.rs      9 passed
tests/verifier.rs      15 passed
Doc-tests mlirmini     ok
```

### CLI

```bash
cargo run --bin mlirmini -- demo                 # 組み込みサンプルを print/verify/rewrite
cargo run --bin mlirmini -- verify  file.mlir    # parse + verify (exit 0/1)
cargo run --bin mlirmini -- print   file.mlir    # parse + verify + round-trip print
cargo run --bin mlirmini -- rewrite file.mlir    # rewrite driver + レポート (stderr)
```

### ライブラリ利用例

```rust
use mlirmini::dialect::DialectRegistry;
use mlirmini::parse::parse_module_text;
use mlirmini::print::print_module;
use mlirmini::verify::verify;
use mlirmini::rewrite::RewriteDriver;

let registry = DialectRegistry::with_defaults();
let src = "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 2 : i64\n    %2 = toycalc.const 3 : i64\n    %3 = toycalc.add %1, %2 : i64\n    toycalc.return %3 : i64\n  }\n}\n";
let mut ir = parse_module_text(src, &registry).unwrap();
assert!(verify(&ir, &registry).is_empty());
let report = RewriteDriver::toycalc_default().run(&mut ir);
println!("{}", print_module(&ir, &registry).unwrap());   // const 5 に畳まれる
println!("{}", report);                                   // converged after 2 iteration(s): ...
```

## 3. 制限 (Limitations / Non-goals)

- TableGen/ODS、traits/interfaces、bufferization、LLVM lowering、Python bindings は **対象外**
- toycalc の世界のみ: 単一ブロックの `toycalc.func` (分岐命令なし)、i64/i1 中心の型
- SSA dominance は **字面上の (lexical) 检查**: op 結果は自 region 内から不可視・block 手前/前 op までが可視。真の dominance 解析 (MLIR の DominanceInfo 相当) は未実装
- generic 形式の region は attribute dict と `{` で曖昧にならないよう常に `({ ... })` 表記。曖昧解消のため generic op の空 region `"x"() {}` は parse 不可 (dict として解釈)
- rewrite driver の legality は「whitelist された pure op のみ dead cleanup」という単純化
- 型は enum + 素の map 相当のみ (shaped type, memref, dialect 定義型はなし)

## 4. ディレクトリ構成

```
rewrite/
  Cargo.toml            crate 定義 (依存ゼロ・std のみ)
  src/
    lib.rs              クレート概要・再 export
    ir.rs               Arena 型 IR コア (Type/Attribute/Value/Operation/Block/Region/Ir)
    dialect.rs          Dialect trait + DialectRegistry
    dialect/builtin.rs  builtin dialect (builtin.module)
    toycalc.rs          toycalc dialect (custom print/parse/verify) + ビルダー
    print.rs            AsmState (値採番) + generic/custom printer
    parse.rs            lexer + recursive descent parser (深さ上限あり)
    verify.rs           verifier (MLIR 風 error: op 名 + 行番号)
    rewrite.rs          pattern trait + driver + toycalc パターン + cleanup
    main.rs             CLI (verify/print/rewrite/demo)
  tests/
    ir_core.rs          IR コア API
    roundtrip.rs        print->parse->print 不変性
    verifier.rs         異常系 (verifier 違反)
    rewrite.rs          畳み込み・同一視・収束・反復上限・benefit 順
    deep_nest.rs        深さ上限の防御
  SPEC.md               形式言語・意味論・制限の仕様
  DESIGN-NOTES.md       クリーンルーム作業記録 (参考にした公開資料)
  LICENSE               独自実装の明記と来歴
```

## 5. セキュリティ姿勢

外部入力は `.mlir` テキストのみ。深いネスト (region 64 段 / attribute 64 段) を
**再帰に入る前に** 拒否する (詳細は SPEC.md §7, tests/deep_nest.rs)。
`unsafe` コードはゼロ、外部依存ゼロ。
