# Lang 言語仕様 (v0.1)

- 言語名: Lang (旧Citrusから2026/10/05改名)。
- 状態: v0.1実装準拠。未決事項は末尾に列挙。
- 関連: `SYNTAX.md` (たたき台・議論記録)、`PLAN.md` (計画)、`langc/` (Rust実装)。
- 更新: 2026/10/05/(utc)/18/00/00 [suzune] 初版。

## 1. 概要・設計思想

Langは汎用的・高速・低レイヤー記述可能な静的型システム言語。Cの低レイヤー性＋Rustの安全性＋コンパイル時最適化の独自機能を持つ独立言語。

- デフォルトで安全・短く、抜け道は明示 (`unsafe` 隔離)。
- 安全性とコンパイル時検知を前提に、コンパイラが自動で高速処理を実現する。
- GCなし。所有権・借用検査 (Rust型、実装範囲は段階的)。

## 2. 字句構造

- キーワード13個 (v0.1凍結): `fn` `let` `mut` `if` `else` `while` `for` `in` `return` `struct` `law` `unsafe` `par`
- リテラル: 整数 (`1_000` 可、既定i32)、浮動小数点、文字列 (`"..."`、escape `\n \t \r \" \\ \0`)、文字 (`'a'`)。
- 演算子: `+ - * / % . .. == != < > <= >= && || ! & ? ^ : , ;` 相当なし `->` `=>` なし。`*` は乗算のみ (ポインタ宣言には使わない)。
- コメント: `//` 行コメント。
- 文終端: 改行。行継続は括弧未閉・行末演算子の場合のみ。`\` 継続なし。セミコロン不要。
- ブロック: `{}` または字下げレイアウト (字下げ列で区切る実装。要追認)。

## 3. 文法 (EBNF骨格)

```ebnf
program   = { item } ;
item      = fn_def | struct_def ;
fn_def    = "fn" ident "(" [ params ] ")" [ "->" type ] block ;
struct_def= "struct" ident fields ;
params    = param { "," param } [ "," ] ;
param     = ident ":" type ;
fields    = { ident ":" type } ;  (* 字下げレイアウト *)
block     = "{" { stmt } "}" | layout ;
stmt      = let_stmt | assign | law_stmt | unsafe_block | par_stmt
          | if_stmt | while_stmt | for_stmt | return_stmt | block | expr ;
let_stmt  = "let" ["mut"] ident [ ":" type ] "=" expr ;
law_stmt  = "law" expr ;
unsafe_block = "unsafe" block ;
par_stmt  = "par" (block | "for" ident "in" expr block) ;
if_stmt   = "if" expr block [ "else" block ] ;
while_stmt= "while" expr block ;
for_stmt  = "for" ident "in" expr block ;
return_stmt = "return" [ expr ] ;
```

## 4. 型

- プリミティブ: `i32` `u32` `i64` `u64` `f32` `f64` `bool` `char` `str` `()`。
- 構造体: `struct` 宣言。リテラルは `Point { x: 1, y: 2 }` (カンマ区切り正式、末尾カンマ可、改行は区切りにならない)。
- 参照: `&T` 共有参照、`&mut T` 可変参照。
- 生ポインタ: `ptr T`。参照外しは後置 `^` (`p^`)。`unsafe` 外での参照外しは禁止。
- 総称型: 括弧は `[]` に統一。`Result[T, E]` (正式)、`Array[T]` `Map[K, V]` `Option[T]` (将来)。
- 型推論: ローカルは推論、関数境界 (引数・戻り値) は明示。戻り値省略は `()` と解釈する実装 (要追認)。

## 5. 所有権・メモリモデル

- Rust型の所有権・move・共有/排他借用・コンパイル時借用検査。高度ライフタイムはv0.2以降。
- Copy型: 整数・浮動・bool・char・unit・共有参照・生ポインタ。それ以外はmove。
- 層構造: 安全コード → 所有権/借用 → 境界検査 → `unsafe` → `ptr`/手動操作。
- `ptr T` は所有権系からの脱出口。`unsafe` 外での生成・参照外し等を制限。

## 6. 文

- `let`/`mut`: 再代入は可変束縛のみ。`&mut` 越しの書込は可。
- 代入: `x = v`、`p.x = v`、`p^ = v` (後者は `unsafe` 内)。
- `law cond`: 事前条件。コンパイル時に証明できれば消去、できなければ実行時検査。偽確定はコンパイルエラー。違反時は条件式を表示。
- `unsafe` ブロック: 生ポインタ操作の隔離域。
- `par`: 並列化可能領域の宣言。「スレッドを作れ」ではなく「この領域は並列実行可能である」という意味。v0.1は受理のみで順次実行。v0.2 CPU並列、v0.3+ GPU。詳細: PLAN.md §10。
  - キャプチャ: `&T` は許可、`&mut T` による共有変更は原則禁止、move は各反復で独立であることを借用検査で保証。par専用の安全性解析は作らず通常のborrow checkerに統合する。
  - 副作用: 効果分類 `Pure`/`ReadOnly`/`LocalMutation`/`Io` は並列可、`GlobalMutation`/`Unknown` は並列不可。証明できない場合は**順次実行へフォールバック** (原則コンパイルエラーにしない)。分類表と実装状況は PLAN.md §10.2 / §10.5。
  - 参照の透過: 参照型変数 `p` の読み取りは参照そのものを返す (Rust と同じ)。`fn g(p: &T) { h(p) }` の転送で暗黙コピーにならない。
  - 価値判定: 安全性 → 並列化可能性 → コストモデル → 並列化の要不要、の4段階。「並列化可能」と「実際に並列実行する」は別。
  - runtime: スレッドプール。pthreadはLangの抽象 (`par`) の下に隠す。
- `if`/`while`: 条件は `bool`。最終式がブロックの値になる。
- `for i in lo..hi`: 範囲は終端を含まない (`0..n` はn回)。将来の包含は別演算子 (`..=` 候補)。
- `return [expr]`: 早期脱出。ローカル借用のreturnは禁止。

## 7. 式・演算子優先順位 (弱→強)

`..` < `||` < `&&` < 比較 < 加減 < 乗除 < 単項・借用 < 後置(`^` `?` 呼出 field)。

- `?`: `Ok` なら中身、`Err` なら現在の関数から伝播 (関数は同じ `E` の `Result` を返すこと)。
- `a..b`: 終端を含まない範囲値。
- 整数演算は符号に応じた命令 (実装詳細)。浮動は `f32`/`f64`。

## 8. エラー処理

- 通常エラー → `Result[T, E]` + `?`。例外はv0.1標準機構にしない。
- 致命的状態 → panic相当 (将来)。低レベル異常 → `unsafe`/runtime。
- 列挙型・バリアントは未定義 (`Ok`/`Err` は組込み)。v0.1対象外か要確認。

## 9. ビルトイン

- print(...): 任意引数を表示。構造体は `Name { f: v, g: v }`、Resultは `Ok(v)`/`Err(e)` 形式 (interp・ネイティブ共通)。
- `Ok(v)` / `Err(e)`: `Result` 構築子。型は文脈 (戻り値注釈等) から推論。

## 10. toolchain (langc)

- `langc file.lang`: 字句・構文・検査まで。
- `langc --run file.lang`: ツリーウォーク実行。
- `langc --emit-llvm file.lang`: LLVM IRテキスト (`.ll`)。
- `langc --build file.lang [--rt runtime/lang_rt.c]`: clang自動検出でネイティブ化、なければ手順表示。
- `langc --fmt file.lang`: AST正規形出力 (コメントは保持しない)。
- `langc --ast file.lang`: ASTダンプ。

## 11. 未決・要追認一覧

1. 波括弧なしブロックの字下げ列区切り (原則2の厳密化)。
2. 戻り値省略=`()` 解釈 (明示必須ルールの緩和)。
3. 列挙型・`match` の仕様 (2026/10/06 着手予定)。以下は**未決**のため、まだ仕様書に
   書かない。ユーザー確認ののち §3 (文法) / §4 (型) / §6 (文) へ確定事項として移す。

   - enum を代数的データ型として扱うか、C風のタグ整数か
   - variant に payload を持たせるか (タプル形式・構造体形式の両方か)
   - `match` は式か文か、あるいは両方か
   - 全 variant 網羅をコンパイル時に要求するか
   - `_` を許可するか、単独の `_` で網羅とみなすか
   - 到達不能 arm をエラーにするか、警告にするか
   - payload の move / borrow の扱い (match が値ごと消費するか)
   - `match` 内での束縛のスコープ (arm 単位か)
   - 各 arm の型を統一するか
4. 生ポインタ越しのフィールドアクセス (`p.x` where p: `ptr`) は検査で拒否中。
5. コメント保持 (formatter)。
6. ldのTEXTREL警告。
7. Windows向けネイティブlink (linker不在のためWSL経由)。

## 12. ターゲット (PLAN準拠)

- v0.1: x86-64 Linux。v0.2: x86-64+ARM64。以降RPi4実機、将来Stella等。
- ARM64検証 (2026/10/05実施): 5例のobject化が成功しAArch64 ELF (e_machine=183) を確認。実機実行は次段階。
