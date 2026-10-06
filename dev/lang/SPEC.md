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
item      = fn_def | struct_def | enum_def ;
fn_def    = "fn" ident "(" [ params ] ")" [ "->" type ] block ;
struct_def= "struct" ident fields ;
enum_def  = "enum" ident [ type_params ] variants ;
type_params = "[" ident { "," ident } "]" ;
variants  = variant { "," variant } ;  (* 字下げレイアウトも許す *)
variant   = ident [ "(" [ types ] ")" | fields ] ;
params    = param { "," param } [ "," ] ;
param     = ident ":" type ;
fields    = { ident ":" type } ;  (* 字下げレイアウト *)
types     = type { "," type } ;
block     = "{" { stmt } "}" | layout ;
stmt      = let_stmt | assign | law_stmt | unsafe_block | par_stmt
          | if_stmt | while_stmt | for_stmt | return_stmt | block
          | match_expr | expr ;
let_stmt  = "let" ["mut"] ident [ ":" type ] "=" expr ;
law_stmt  = "law" expr ;
unsafe_block = "unsafe" block ;
par_stmt  = "par" (block | "for" ident "in" expr block) ;
if_stmt   = "if" expr block [ "else" block ] ;
while_stmt= "while" expr block ;
for_stmt  = "for" ident "in" expr block ;
return_stmt = "return" [ expr ] ;

(* match は式。文の位置にも置ける (値は破棄) *)
match_expr = "match" expr "{" { match_arm } "}" ;
match_arm  = pattern "->" expr ;
pattern    = wildcard | lit_pattern | variant_pattern | ident ;
wildcard    = "_" ;
lit_pattern = bool | integer ;
variant_pattern = ident [ "(" [ patterns ] ")" | "{" [ field_pats ] "}" ] ;
patterns   = pattern { "," pattern } ;
field_pats = ident { "," ident } ;
```

`match` の scrutinee は式 (`match x {`)。`match` 式は文の位置にも置ける。

## 4. 型

- プリミティブ: `i32` `u32` `i64` `u64` `f32` `f64` `bool` `char` `str` `()`。
- 構造体: `struct` 宣言。リテラルは `Point { x: 1, y: 2 }` (カンマ区切り正式、末尾カンマ可、改行は区切りにならない)。
- 参照: `&T` 共有参照、`&mut T` 可変参照。
- 生ポインタ: `ptr T`。参照外しは後置 `^` (`p^`)。`unsafe` 外での参照外しは禁止。
- 総称型: 括弧は `[]` に統一。`Result[T, E]` と `Option[T]` は v0.2 で正式 (どちらも ADT、
  §6.1)。`Array[T]` `Map[K, V]` は将来。
- 列挙型 (v0.2): **payload 付き代数的データ型 (ADT)**。 Details は §6.1。
  - variant は名前付き。payload は有無どちらでも可、複数可。
  - 型パラメータが使える: `enum Result[T, E] { Ok(T)  Err(E) }`。
  - 実行時表現は `tag` + 最大 variant payload サイズの inline union。
  - **直接再帰は禁止**。再帰する型は `Box[T]` 等の明示的 indirection で間接化する。
  - 各 variant を個別に heap allocation しない。通常は値型。
  - C 風整数 enum は本仕様に含めない。固定整数表現が要る場面 (FFI・プロトコル・
    ハードウェアレジスタ・ファイルフォーマット) は、将来の `repr`/ABI 指定機能として
    別軸で導入する。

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

### 6.1 列挙型と `match` (v0.2 — 2026/10/06 ユーザー確定)

#### 列挙型 (ADT)

Lang の `enum` は **payload 付きの代数的データ型**である。C 風整数 enum を
基本仕様にしない。

```lang
enum Shape {
    Point
    Circle(f64)
    Rect { w: f64, h: f64 }
}

enum Result[T, E] {
    Ok(T)
    Err(E)
}
```

- variant は名前付き。payload は有無どちらでも可、複数可。タプル形式 `Circle(f64)` と
  構造体形式 `Rect { w: f64, h: f64 }` の両方がある。
- 型パラメータが使える。`Result[T, E]` はその代表例で、既存の組込み `Result` + `?` と
  一貫させる (v0.2 で enum 版を実装する)。
- v0.2 の範囲は「型パラメータ」「variant payload への型パラメータ利用」「match での型
  解決」「Result + ?」「基本的な型検査」まで。複雑な generic constraint、trait/typeclass、
  associated type、高度な specialization、複雑な型推論は後回し。
- 実行時表現は `tag` + 最大 variant payload サイズの inline union:

  ```
  ┌──────────┬────────────────┐
  │ tag      │ payload (union)│
  ├──────────┼────────────────┤
  │ variant  │ 最大payload    │
  └──────────┴────────────────┘
  ```

  `match` は tag を調べて該当 variant の payload を取り出す (tag dispatch)。
- **直接再帰は禁止**。`Cons(T, List[T])` のように書くとサイズが確定しない。再帰する型は
  `Box[T]` 等の明示的 indirection で間接化する。`Box[T]` は所有 heap allocation であり、
  move/borrow は通常の所有権システムで扱われる。
- 各 variant を個別 heap allocation しない。通常は値型として扱う。
- 固定整数表現が要る場面 (C ABI・プロトコル・ハードウェアレジスタ・ファイルフォーマット) は、
  enum の別モードではなく**将来の `repr`/ABI 指定機能**として別軸で導入する。
  v0.2 では後回し。

#### `match`

- `match` は**式**であり、文の位置にも置ける (値は破棄される)。
- scrutinee の型は **enum / bool / 整数型**。pattern は **enum variant / `true`・`false` /
  整数リテラル / `_`** の4系統。整数範囲 pattern (`0..10 =>`) は v0.2 では入れない
  (既存の `0..n` は range *expression* であり、pattern とは別のもの)。
- **網羅検査はコンパイル時検査**。未網羅は**コンパイルエラー**。実行時の既定値は持たない。
- **到達不能 arm もコンパイルエラー**。ただし単純な「同じ pattern の重複検出」では
  なく、**pattern coverage analysis (pattern matrix)** として実装する:

  ```
  match → pattern coverage analysis
            ├─ 未網羅      → error
            ├─ 到達不能arm → error
            └─ 完全網羅    → OK
  ```

  例: `_` を先に書くと以降の arm が到達不能、同一 variant の重複も error、
  完全網羅は OK。将来はネストした pattern や `Some(x)` 等にも拡張できる構造にする。
- 警告は将来、「冗長だが意味上は到達可能」のような**到達不能とは別の lint 領域**に
  分離する。
- **所有権: `match` は独自のルールを作らない**。通常の式と同じで、
  対象式の型と value category、pattern によって決まる。

  | 対象 | match 後 |
  | --- | --- |
  | `match x` | 原則 move / consume |
  | `match &x` | `x` は使用可能 (共有借用) |
  | `match &mut x` | `x` は排他借用中のみ (以降の使用が制限される) |
  | Copy 型 | copy なので消費されない |

  pattern 側に参照 pattern (binding mode) は導入しない。v0.2 では上表の基本形で
  足りる。

- **arm 内束縛は arm 単位のローカルスコープ**。その arm の body 内だけで有効で、
  `match` 全体の後にはリークしない。所有権・借用とも自然に統合される
  (arm 内で束縛した値を move するなら、その arm の所有権状態として処理される)。

  ```lang
  match x {
      Some(v) => consume(v)
      None => {
          // v は存在しない
      }
  }
  ```

- **全 arm の結果型は統一する**。`match` は式なので、値として使う場合は全 arm が
  同じ型を返す。`()` を返す文相当の `match` も同じ型規則に従う。

  ```lang
  let x = match value {
      A => 10
      B => 20
  }                          // x: i32

  let y = match value {
      A => 10
      B => "hello"
  }                          // 型エラー
  ```

- **構築は修飾あり、pattern は修飾なし**。役割を分けることで、variant 名が
  異なる enum 間で衝突しても構築側が曖昧にならない。pattern 側では match 対象の型が
  既に分かっているため、毎回 `Shape.Circle` と書かせる必要がない。

  ```
  構築     Shape.Circle(1.0) / Shape.Rect { w: 10.0, h: 20.0 } / Shape.Point
  pattern  Circle(r) / Rect { w, h } / Point
  ```

- **arm は改行区切り**。セミコロンは使わない。Lang の「改行による文の区切り」と
  既存方針を揃える。1行形式や trailing comma は将来的必要なら追加するが、
  v0.2 では不要。

  ```lang
  match shape {
      Point => 0
      Circle(r) => r
      Rect { w, h } => w * h
  }
  ```

#### 標準的な sum type (v0.2)

`Option[T]` を v0.2 に含める。`Result[T, E]` と同じく、**enum 機構そのものの特別扱いでは
なく、標準ライブラリ側の型**として、通常の enum 機構で表現する。

```lang
enum Option[T] {
    Some(T)
    None
}

enum Result[T, E] {
    Ok(T)
    Err(E)
}

fn value(x: Option[i32]) -> Result[i32, Error] {
    match x {
        Some(v) => Ok(v)
        None => Err(Error.Missing)
    }
}
```

`Result[T, E]` と `Option[T]` を揃えることで、Lang の標準的な sum type として
確立する。どちらも**同一の ADT 機構**から生成され、runtime representation も
`tag` + inline payload で同じものを使う。`Option[i32]` と `Result[i32, Error]` を
特別扱いする必要はない。

#### `Result` は特殊な組込み型にしない (2026/10/06 確定)

`Result[T, E]` は通常の ADT である。`Ok(value)` / `Err(error)` は enum variant であり、
`match` で普通に使える。**`Result` だけが特別な runtime representation を持つ、
という設計は採らない。** 二重体系を残さないため。

```lang
enum Result[T, E] {
    Ok(T)
    Err(E)
}

match result {
    Ok(value) => ...
    Err(error) => ...
}
```

#### `?` は `Result` ADT の上に構築された言語構文

`?` 自体は残す。単なる enum 操作の糖衣というより Lang のエラー伝播構文なので、
AST/IR では専用の `Propagate` として持つ。意味は次と同等:

```
foo()?
  ≡  match foo() {
        Ok(v) => v
        Err(e) => return Err(e)
     }
```

- v0.2 では **`Result[T, E]` に対してのみ許可**。`some_option?` はエラー。
  独自の error-propagation protocol を許す余地は将来に残すが v0.2 では不要。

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
3. ~~列挙型・`match` の仕様~~ → **2026/10/06 解決**。§6.1 に確定事項を記載。
   - 列挙型 = payload 付き ADT。C風整数enum は基本仕様にしない (将来の `repr`/ABI 機能に分離)。
   - 型パラメータ (`enum Result[T, E]`) は v0.2 で実装。
   - 実行時表現 = `tag` + 最大 payload の inline union。直接再帰は禁止、`Box[T]` で間接化。
   - `match` は式。enum / bool / 整数の3系統。
   - 網羅検査はコンパイル時 error。到達不能 arm もコンパイル error (pattern coverage analysis として実装)。
   - 所有権は既存の move/borrow 規則に従う (`match x` / `match &x` / `match &mut x`)。match 独自規則は作らない。
4. 生ポインタ越しのフィールドアクセス (`p.x` where p: `ptr`) は検査で拒否中。
5. コメント保持 (formatter)。
6. ldのTEXTREL警告。
7. Windows向けネイティブlink (linker不在のためWSL経由)。
8. 非Copy値の二重 move 検出漏れ (2026/10/07 発見・v0.2既知制限)。
   `print(pt)` を2回書いても通る。Move イベントが連続し間に Read/Borrow が無いと
   検出されない (borrow/checker のイベントモデルの既存の穴。`match` とは無関係)。
   修正は move 検査の再設計になるため v0.2 では見送り、ここに記録する。

## 12. ターゲット (PLAN準拠)

- v0.1: x86-64 Linux。v0.2: x86-64+ARM64。以降RPi4実機、将来Stella等。
- ARM64検証 (2026/10/05実施): 5例のobject化が成功しAArch64 ELF (e_machine=183) を確認。実機実行は次段階。
