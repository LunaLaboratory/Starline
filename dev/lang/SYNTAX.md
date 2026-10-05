# Citrus 構文たたき台 (草案 v0.2)

- 状態: たたき台。5項目確定済み (下記「決定事項」)、残りは議論・修正用。
- 言語名: Citrus (2026/10/05命名)。
- 作成: 2026/10/05/(utc)/12/05/00 [suzune]
- 更新: 2026/10/05/(utc)/12/15/00 [suzune] 5項目確定・言語名記録
- 確定済み三軸: 参照=Rustベース独自記号、文=改行終端 (継続行は終わらない)+`{}` ブロック、重点=安全性・コンパイル時検知+自動高速化。

## 原則

1. 文は改行で終わる。行継続中 (括弧未閉・行末が二項演算子) は終わらない。`\` 継続はなし。
2. ブロックは `{}`。インデントは意味を持たないが formatter が強制する。
3. セミコロンは不要。空文もなし。
4. `*` は使わない。宣言と参照外しの混乱 (Cの欠点) を記号分離で消す。
5. 最終式が戻り値 (Rust式)。`return` は早期脱出用。

## キーワード (v0.1コア)

`fn` `let` `mut` `if` `else` `while` `for` `in` `return` `struct` `law` `unsafe` `par`

## 組み込み型と総称型 (v0.1)

`i32` `u32` `i64` `u64` `f32` `f64` `bool` `char` `str` `()` (unit)

総称型の括弧は `[]` に統一 (2026/10/05確定)。`<>` は比較 (`<` `>`) との文脈依存を増やすため不採用。

- `Array[i32]`、`Map[str, User]`、`Result[i32, Error]`、`Option[User]`
- 型レベルの構造を今後増やす場合も `[]` に寄せる。

## 参照・ポインタ (2026/10/05 確定)

| 意味 | 記法 | 備考 |
|---|---|---|
| 共有参照 | `&T` | 読取のみ。Rustと同じ |
| 可変参照 | `&mut T` | 書込可。Rustと同じ |
| 生ポインタ | `ptr T` | `*` を廃し語で書く。読書性の独自点 |
| 生ポインタの参照外し | `p^` | 後置 `^`。宣言と使用が別記号になる |

## 例1: hello (v0.1到達条件)

```
fn main()
    print("hi")
```

## 例2: 変数・関数

```
fn add(a: i32, b: i32) -> i32
    a + b

fn main()
    let x = add(2, 3)
    let mut y: i32 = 0
    y = x * 2
    print(y)
```

## 例3: 分岐・ループ

```
fn abs(x: i32) -> i32
    if x >= 0
        x
    else
        0 - x

fn total(n: i32) -> i32
    let mut s = 0
    for i in 0..n
        s = s + i
    s
```

範囲 `0..n` は終端を含まない (2026/10/05確定)。`0, 1, ..., n-1` のn回反復。終端包含が必要になれば別演算子 (`..=` 候補) を設けるが、v0.1は `..` のみ。

## 例4: 構造体・参照

```
struct Point
    x: i32
    y: i32

fn move_x(p: &mut Point, dx: i32)
    p.x = p.x + dx

fn main()
    let mut pt = Point { x: 1, y: 2 }
    move_x(&mut pt, 5)
    print(pt.x)
```

構造体リテラルは式として定義し、文脈で解釈する (2026/10/05確定)。複数行リテラルのフィールド区切りはカンマ要求を既定候補とし、parser実装時に検証する。

```
let p =
    Point {
        x: 1,
        y: 2,
    }
```

## 例5: 生ポインタ (unsafe隔離)

```
fn poke(p: ptr i32, v: i32)
    unsafe
        p^ = v
```

## 例6: エラー (Result・? 暫定)

```
fn div(a: i32, b: i32) -> Result[i32, DivErr]
    if b == 0
        return Err(DivZero)
    Ok(a / b)

fn calc(a: i32, b: i32) -> Result[i32, DivErr]
    let q = div(a, b)?
    q * 2
```

## 例7: law (契約注釈・暫定)

```
fn div(a: i32, b: i32) -> i32
    law b != 0
    a / b
```

- v0.1 (2026/10/05確定): `law` は事前条件。「コンパイル時に証明できれば消え、証明できなければ実行時に検査する」。
  - 静的: 定数式、明らかな比較、コンパイル時に値が確定する条件 (定数畳み込みの範囲)。
  - 実行時: 静的に証明できない law。違反時は条件式と引数値を出す。
  - 将来: 型情報、範囲解析、データフロー解析、不変条件の推論、より高度な証明。
  - v0.1で複雑な証明 (外部関数・大域状態の絡む条件の完全証明) は作らない。

## 例8: par (並列注釈・暫定)

```
fn render_all(n: i32)
    par for i in 0..n
        render(i)
```

- v0.1: 注釈は受理するが単に順次実行する (意味論を先に固める)。
- v0.2: 純粋な反復をスレッドプールで自動分割する。

## EBNF骨格 (暫定)

```ebnf
program   = { item } ;
item      = fn_def | struct_def ;
fn_def    = "fn" ident "(" [ params ] ")" [ "->" type ] nl block ;
struct_def= "struct" ident nl indent_field_list ;
block     = "{" nl { stmt nl } "}" | nl { stmt nl } ;
stmt      = "let" ["mut"] ident [ ":" type ] "=" expr
          | expr "=" expr
          | "law" expr
          | "unsafe" block
          | "par" ("for" ident "in" expr block | block)
          | "if" expr block [ "else" block ]
          | "while" expr block
          | "for" ident "in" expr block
          | "return" [ expr ]
          | expr ;
expr      = ... ;  (* 優先順位: ? < || < && < 比較 < 加減 < 乗除 < 単項 < 後置^・呼出・ field *)
type      = ident | "&" ["mut"] type | "ptr" type | "Result" "[" type "," type "]" ;
nl        = (* 改行。ただし行継続中は除く *) ;
```

行継続の規則: 未閉じの `(` `[` `{` がある行、または行末が二項演算子・`.`・`?` の行は継続する。

## 決定事項 (2026/10/05 ユーザー確定)

1. `ptr T` / `p^` を採用。`deref(p)` は関数呼び出しに見え、`p.val` は値かフィールドか曖昧になるため不採用。`&T`/`&mut T`/`ptr T`/`p^` の対称性がCitrusの個性。
2. 総称型は `[]` (`Result[i32, DivErr]`、`Array[i32]`、`Map[str, User]`、`Option[User]`)。`<>` は比較との文脈依存のため不採用。
3. `0..n` は終端を含まない (`0..n-1` のn回反復)。将来の包含は別演算子 (`..=` 候補)。v0.1は `..` のみ。
4. 構造体リテラルは文脈依存で解釈し、式として明確に定義。複数行のフィールド区切りはカンマ要求が既定候補。parser実装時に検証。
5. `law` はv0.1で限定的静的検査+実行時検査 (上記例7)。将来は範囲解析・データフロー・推論・高度証明へ段階拡大。

残りの議論用事項:

- [ ] 構造体リテラルとブロック `{}` の衝突は文脈で解釈するが、改行終端との相互作用を parser で検証する。
