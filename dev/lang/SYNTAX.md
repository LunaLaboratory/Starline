# lang 構文たたき台 (草案 v0.1)

- 状態: たたき台。確定ではなく、議論・修正用。
- 作成: 2026/10/05/(utc)/12/05/00 [suzune]
- 確定済み三軸: 参照=Rustベース独自記号、文=改行終端 (継続行は終わらない)+`{}` ブロック、重点=安全性・コンパイル時検知+自動高速化。

## 原則

1. 文は改行で終わる。行継続中 (括弧未閉・行末が二項演算子) は終わらない。`\` 継続はなし。
2. ブロックは `{}`。インデントは意味を持たないが formatter が強制する。
3. セミコロンは不要。空文もなし。
4. `*` は使わない。宣言と参照外しの混乱 (Cの欠点) を記号分離で消す。
5. 最終式が戻り値 (Rust式)。`return` は早期脱出用。

## キーワード (v0.1コア)

`fn` `let` `mut` `if` `else` `while` `for` `in` `return` `struct` `law` `unsafe` `par`

## 組み込み型 (v0.1)

`i32` `u32` `i64` `u64` `f32` `f64` `bool` `char` `str` `()` (unit)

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

- v0.1: `law` は事前条件。実行時検査 + 可能な範囲で静的検査する。
- 違反時のエラーメッセージに条件式と引数値を出す (フィードバック要件)。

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

## 未決事項 (議論用)

- [x] 2026/10/05確定: `&T`=共有参照、`&mut T`=可変参照、`ptr T`=生ポインタ、`p^`=生ポインタの参照外し。
- [ ] `Result[i32, E]` の括弧は `[]` か `<>` か。`<>` は比較と衝突しやすいため暫定 `[]`。
- [ ] `for i in 0..n` の範囲は終端を含むか含まないか (暫定: 含まない。Rust式)。
- [ ] 構造体リテラル `Point { x: 1 }` とブロック `{}` の衝突は文脈で解釈するが、改行終端との相互作用を parser で検証する。
- [ ] `law` の静的検査の範囲 (v0.1は実行時+単純な定数畳み込みまでか)。
