# String/RegExp conformance 2 (branch `string-regexp-conformance2`)

起点: `fix/function-hoisting` @ `392f7f30`。担当: aozora(v1)。

## 実装した内容 (`crates/starail-engine/src/vm.rs`)

1. **matchAll iterator protocol**
   - `match_all_impl` は一致配列ではなく `new_collection_iter(results, 1)` を返す。
   - 戻り値は `.next()` と `[Symbol.iterator]()` を持つ iterator になり、
     `Array.isArray(...)` は `false`。for-of / spread / 手動 `next()` が動く。

2. **replace / replaceAll callable 置換**
   - `ReplaceMatch` と `collect_replace_matches` / `apply_replacements` を追加し、
     `StrReplace` / `StrReplaceAll` / `RegExpSymbolReplace` を共通実装に統一。
   - callable 置換に `(match, ...captures, position, input[, groups])` を渡す。
     名前付きグループがある場合のみ末尾に `groups` オブジェクトを渡す。
   - callable が投げた例外を catch へ伝播させるため、VM 側で 2 点を修正:
     - `sync_call_value`: 呼出し元の catch へ IP がジャンプした場合はスタックから
       戻り値を pop しない (`sync_new_value` と同じ `jumped` 判定)。
     - `invoke_method`: 同様に IP ジャンプ時は builtin の戻り値を積まない
       (catch ハンドラの例外値を壊さないため)。これは配列メソッド等の
       コールバック全般に効く一般修正。
   - `StrReplaceAll` は RegExp (g 必須・非 g は TypeError) と callable に対応。
     空文字列検索は UTF-16 境界すべてに置換を挿入する。
   - `apply_substitution` に名前付きグループの値を渡し、`$<name>` が動作する。

3. **UTF-16 インデックス**
   - 文字列検索の `match` / `search` は Rust の byte offset ではなく
     UTF-16 code unit 数を `index` として返すよう修正 (😀 などの BMP 外文字でずれていた)。
   - 置換のスライスも UTF-16 code unit で行う。

4. **locale methods**
   - `String.prototype.toLocaleLowerCase` / `toLocaleUpperCase` を追加
     (既定ロケール動作、locale 引数は受け付けるが未対応)。

5. **テスト**
   - `tests/string_regexp_edge.rs` を新規追加 (17 tests)。
   - 既存 `regexp_conformance.rs` (12) / `string_methods.rs` (13) は維持。
   - `cargo test` _full suite green_ (381 + その他すべて 0 failed)。

## 未対応・制限

- **孤立サロゲート (lone surrogates)**: 文字列は Rust `String` (UTF-8) で保持しているため、
  `\uD800` のような孤立サロゲートは U+FFFD に lossy 変換される。
  完全対応には WTF-8 相当の内部表現への変更が必要で、今回のスコープ外。
  對となるサロゲートペア (絵文字など) の UTF-16 インデックスは正しく動作する。
- **Unicode property escapes**: `\p{L}` / `\p{Letter}` / `\p{Script=...}` /
  `\p{White_Space}` などの主要カテゴリは regress クレートにより動作。
- **locale 依存の並び替え / 大文字小文字**: `localeCompare` はコード順、
  toLocale* は既定ロケールのみ。ロケール固有の規則 (Turkish I など) は未対応。
- **matchAll の遅延評価**: 仕様は iterator が遅延してマッチを進めるが、
  本実装は呼出し時に一致列を先に計算して iterator で包む (外部挙動はほぼ同等)。
