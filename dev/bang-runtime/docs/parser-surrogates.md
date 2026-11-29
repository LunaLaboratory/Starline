# str1a: oxc パーサ側の UTF-16 コードユニット保持

## 問題

str1b で VM の文字列は `JsString` (UTF-16 コードユニット列) になったが、
oxc が作る AST から Bang AST へ落とす時点で Rust の `String` に変換していたため、
ソース中の `"\uD800"` のような孤立サロゲートが U+FFFD に潰れていた。

## oxc の符号化を利用する

oxc 0.153 の `StringLiteral` / `TemplateElement` は孤立サロゲートを捨てず、
`lone_surrogates: bool` フラグと次のエスケープ表現で保持している。

- 孤立サロゲート `XXXX` → `U+FFFD` + 4桁の16進数
- 実在の `U+FFFD` → `U+FFFD` + `fffd`

これは oxc 自身の ESTree デシリアライザ
(`value.replace(/\uFFFD(.{4})/g, ...)`) と同じ規則。
`jsstring::from_oxc_string(value, lone_surrogates)` がこれを復号して
`JsString` のコードユニット列へ戻す。ソース文字列を自前で再パースする必要はない。

## 変更した経路

1. `parser.rs`
   - 文字列リテラル / ディレクティブ / enum 初期値: `string_literal_expr` で復号。
   - タグなしテンプレート: **cooked** 値を使う (旧実装は raw を使っていたため
     エスケープが展開されず孤立サロゲートも届かなかった)。cooked が `None` の
     不正エスケープは diagnostics で既に弾かれるが、念のため raw へフォールバック。
   - タグ付きテンプレート: cooked を復号して `JsString` に、raw は生文字列のまま保持。
2. `ast.rs`: `Expr::String` / `TemplatePart::Str` / `TaggedTemplate.cooked` の
   ペイロードを `JsString` に変更。
3. `vm.rs`: `Op::ConstString` / `Op::TaggedTemplate.cooked` を `JsString` に変更し、
   実行時に `alloc_jsstring` でヒープへ確保。raw は `JsString::from_str` で変換。

## テスト

`tests/parser_surrogates.rs` (13件) で AST レベルのコードユニット과
VM レベルの `length` / `charCodeAt` / `JSON.stringify` / 連結 /
タグ付きテンプレートの cooked と raw を検証。`jsstring.rs` 内にもデコーダの
単体テストを追加。

## 未対応 (スコープ外)

- オブジェクトのプロパティキーは `String` (`ObjKey::Str`) のままなので、
  `{ "\uD800": 1 }` のキーは U+FFFD になる。キー表現全体の UTF-16 化が必要。
- 正規表現リテラルのパターンも `String` のまま。

## 検証時のビルド設定

E: ドライブの容量とメモリを節約するため、以下を指定した。

```
CARGO_BUILD_JOBS=1
CARGO_PROFILE_DEV_DEBUG=0
CARGO_INCREMENTAL=0
CARGO_TARGET_DIR=C:\Users\neko-\AppData\Local\Temp\starail-str1a-target
```

`cargo test --no-fail-fast`: 新規 13 件を含む全テストが green。
ただし `string_regexp_edge::named_groups_and_indices_in_exec_and_match_all` は
起点 `0bc77559` の時点で既に失敗している既知の不具合 (別スコープ)。
