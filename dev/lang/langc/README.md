# langc

LangコンパイラのRust実装。SYNTAX.md・PLAN.mdに基づく (旧Citrusから改名)。

## 進捗

- [x] lexer (`src/lexer.rs`): 改行終端・行継続・`//` コメント・独自記号 (`^`、`..`)。`cargo test` で検証。
- [x] parser (`src/parser.rs`・`src/ast.rs`): 再帰下降 + Pratt。`{}` または字下げレイアウトのブロック。`cargo test` で検証。
- [x] checker (`src/checker.rs`): 型検査・所有権・借用検査 (基本)。`cargo test` で検証。
- [x] Lang IR (`src/ir.rs`): 型確定の構造化IR。`cargo test` で検証。
- [x] interp (`src/interp.rs`): ツリーウォーク実行器。`langc --run` でhello等が実行できる。`cargo test` で検証。
- [x] codegen (`src/codegen.rs`): Lang IR→LLVM IRテキスト。`langc --emit-llvm` で `.ll` を出す。`cargo test` で検証。
- [x] fmt (`src/fmt.rs`): AST正規形出力。`langc --fmt`。冪等性をテスト。コメント保持は将来対応。
- [x] law静的検査 (`src/ir.rs` const_eval): 定数式は畳み込み、真なら消去、偽ならコンパイルエラー。違反時は条件式を表示。
- [x] SPEC (`projects/software/lang/SPEC.md`): v0.1仕様書。未決・要追認つき。
- [x] 耐性テスト (`src/fuzz.rs`): 破壊的入力300種・深いネストでpanicなしを検証。
- [x] ARM64検証: `lang-llvm-check.py --triple aarch64-unknown-linux-gnu` で5例がAArch64 ELF object化 (e_machine=183確認)。
- [x] print拡張: 構造体・Resultのネイティブ表示 (raw系runtime関数)。6例でinterpと完全一致。
- [x] par CPU並列 (v0.2 Phase 2): 本体を引き上げて `lang_par_for` に渡す。スレッドプール (pthread) + コストモデルで逐次フォールバック。キャプチャは ctx 構造体で渡す。`&T` / Copy型は並列化、`&mut T` は安全側で逐次 (PLAN 10.1)。
- [x] par 副作用解析 (v0.2 Phase 3, `src/effect.rs`): 効果分類 `Pure`/`ReadOnly`/`LocalMutation`/`Io`/`GlobalMutation`/`Unknown`。並列安全と証明できなければ逐次フォールバック (PLAN 10.2)。分類表は PLAN §10.2。
- [x] par 判定の可視化: `LANG_PAR_TRACE=1` で安全性段階の判定理由を stderr に出力。
- [x] ネイティブE2E (WSL): `agents/tools/lang-wsl-check.py` で llvmlite verify + object 化 → gcc link。examples 7例で `--run` (interp) とネイティブ実行の出力が一致。
- [ ] ネイティブコンパイル (LLVM toolchain未導入のため後段。runtime.cも要作成)。

## ビルド・実行

```sh
cargo test
cargo run -- examples/hello.lang
cargo run -- --run examples/hello.lang
cargo run -- --emit-llvm examples/hello.lang
cargo run -- --build examples/hello.lang   # clangがあればネイティブ化、なければ手順表示
cargo run -- --fmt examples/hello.lang     # 正規形出力 (コメントは保持しない・将来対応)
```

## ランタイム

`runtime/lang_rt.c` が `lang_print_*` の実体。WSLのgccで `-Wall -Wextra` 検証済み。

## ネイティブE2E (2026/10/06〜 標準: WSL内)

**LangのテストはWSLのUbuntu内で実行する (2026/10/06ユーザー指示)。**

```powershell
wsl -- sh "/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice/agents/tools/lang-wsl-e2e.sh"
```

`cargo test` → `.ll` verify → object → gcc link → interp一致まで一括。`ALL OK` で合格。
- WSL側: rustup 1.99.0 (ユーザー空間)、llvmlite 0.50.0 (pip --user)、gcc 13.3。
- 旧手順 (Windows llvmlite) は参考のみ。distro版llvmlite (0.42+LLVM14) はopaque pointer非対応で不可。

## 拡張子

`.lang` を使う (Lang source)。

## 再開用

- 仕様: `../SYNTAX.md`、`../PLAN.md`
- 記録: `../../../agents/docs/agents-log.md`、`git log`
