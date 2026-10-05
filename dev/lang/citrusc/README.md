# citrusc

CitrusコンパイラのRust実装。SYNTAX.md・PLAN.mdに基づく。

## 進捗

- [x] lexer (`src/lexer.rs`): 改行終端・行継続・`//` コメント・独自記号 (`^`、`..`)。`cargo test` で検証。
- [x] parser (`src/parser.rs`・`src/ast.rs`): 再帰下降 + Pratt。`{}` または字下げレイアウトのブロック。`cargo test` で検証。
- [x] checker (`src/checker.rs`): 型検査・所有権・借用検査 (基本)。`cargo test` で検証。
- [ ] Citrus IR・LLVM backend (toolchain未導入のため後段)。
- [ ] LLVM backend (toolchain未導入のため後段。Win/WSLとも `llvm-config` なしを2026/10/05確認)。

## ビルド・実行

```sh
cargo test
cargo run -- examples/hello.ctr
```

## 拡張子

`.ctr` を使う (Citrus source)。

## 再開用

- 仕様: `../SYNTAX.md`、`../PLAN.md`
- 記録: `../../../agents/docs/agents-log.md`、`git log`
