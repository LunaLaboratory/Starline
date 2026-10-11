# swcmini — Specification

This document specifies the observable behaviour of the crate. Where the
specification says "must", an acceptance test covers it; anything not
specified here is undefined behaviour (and typically an error).

## 1. Pipeline

```
compile(src) = emit(erase(parse(src)))
```

`parse` is fail-fast: the first [`Diagnostic`] is returned and no partial AST is
produced. `erase` removes TypeScript-only constructs. `emit` prints JavaScript.

## 2. Lexer

Tokens: `Ident`, `Num`, `Str`, `Punct`, and a trailing `Eof` token.

- **Identifiers**: `[A-Za-z_$]` start, then Unicode alphanumerics, `_`, `$`.
  Keywords are lexed as identifiers; the parser decides where they are legal.
- **Numbers**: decimal (`1`, `1.5`, `1e3`, `1_000`), `0x`/`0b`/`0o` radix
  literals, `n` bigint suffix. A letter/`_`/`$` glued to a number is a lex
  error (`InvalidNumber`).
- **Strings**: `"…"` and `'…'` with escapes `\n \t \r \b \f \v \0 \\ \" \'`,
  `\xHH`, `\uHHHH`, `\u{…}`; the stored token text is the **decoded** value.
  A raw newline before the closing quote is an error (`UnterminatedString`).
- **Comments**: `//` to end of line and `/* … */` (non-nesting) are skipped.
  An unterminated block comment is an error (`UnterminatedComment`).
- **Punctuators**: longest match wins. `?.` is optional chaining unless a
  digit follows (`a?.5:b` is a conditional).
- **Whitespace**: ASCII + Unicode whitespace, and a leading BOM, are skipped.

## 3. Spans and positions

- `Pos { byte, line, col }`: byte offset into the source, 1-based line,
  1-based **character** column (Unicode scalar values, not bytes).
- `Span { start, end }` is half-open; `Span::text(src)` returns the covered
  text.
- Statements and object-literal properties carry spans; sub-expressions
  generally do not.
- CRLF counts as one line break.

## 4. Parser (grammar subset)

Statements: expression statements, `let`/`const`/`var` (with multiple
declarators, optional type annotations and definite-assignment `!`),
`function` (async, optional type parameters and return type, overload
signatures without bodies), `interface`, `type` alias, `enum` and `const enum`,
`declare` on all of those, `import` (side-effect, default, namespace, named,
`type`-only, combinations), `export` (named, `*`, `* as ns`, `default`,
re-exported named, declaration), blocks, `if`/`else`, `for` (C-style, `of`,
`in`), `while`, `do…while`, `return`, `throw`, `break`/`continue` with labels,
empty statements.

Expressions: identifiers, literals (`number`, `string`, `true`/`false`,
`null`, `this`), arrays (with holes and spreads), object literals (shorthand,
computed keys, methods, `get`/`set`, spreads), function expressions, arrows
(params may have types/defaults/rest, expression or block bodies), `new`
(with/without arguments), calls (with spreads and `?.` optional calls),
member access (`.name`, `[expr]`, `?.`), unary (`! + - ~ typeof void delete
await`, prefix `++`/`--`), postfix `++`/`--`, binary operators with the
standard precedence table, logical `&& || ??`, conditional, assignment
(including compound and `&&=`/`||=`/`??=`), TS `as T` / `as const` and postfix
`!`.

Types (parsed only to be erased): references with type arguments, arrays,
tuples, function types, inline object types, unions, intersections,
parenthesised types, literal types, `keyof`, indexed access, `typeof`,
`const`. Interface members: properties (with `?`/`readonly`), methods,
index signatures, call and construct signatures, `get`/`set` signatures.

Restrictions:

- No destructuring patterns in bindings or parameters.
- No comma expressions (except in call arguments, arrays and declarator lists).
- Class declarations are **not** supported (`class` lexes as a keyword and
  produces an error when used as a declaration).
- Template literals and regex literals are not supported.
- Keywords cannot be used as binding names (they are fine as property names).

### Semicolon insertion (ASI-lite)

Statements end at `;`, at `}`, at EOF, or when the next token is on a later
line than the statement's last token (which also stops the restricted
productions `return` / `throw` / `break` / `continue`).

### Nesting limit

`MAX_DEPTH = 192` parser recursion frames. Exceeding it is
`NestingTooDeep { limit: 192 }`. Observed boundaries (tested): 61 nested
parentheses, 188 prefix unary operators, 192 nested blocks. Flat chains of any
length are *not* bounded by this limit and never overflow the stack (parser,
transform and printer all handle them iteratively).

## 5. Diagnostics

| Code | Kind | Meaning |
|---|---|---|
| `E0101` | `UnexpectedToken { found }` | token cannot continue the construct |
| `E0102` | `UnexpectedEof { expected }` | input ended where a token was required |
| `E0103` | `ExpectedExpression { found }` | an expression was required |
| `E0201` | `UnterminatedString` | string literal not closed |
| `E0202` | `UnterminatedComment` | block comment not closed |
| `E0203` | `InvalidNumber { text }` | numeric literal with an identifier tail |
| `E0204` | `UnexpectedChar { ch }` | character that starts no token (e.g. a backtick) |
| `E0301` | `NestingTooDeep { limit }` | nesting limit exceeded |

`Diagnostic::render(src)` prints `error[CODE]: message`, a `--> path:line:col`
line and the source line with a caret under the span. Codes are stable.

## 6. Transform (type erasure)

| Input | Output |
|---|---|
| `interface`, `type`, `declare` (any) | removed |
| parameter / variable / return type annotations | removed |
| `?` optional markers, `!` definite assignment | removed |
| generic type parameter lists | removed |
| `expr as T`, `expr as const`, `expr!` | `expr` |
| function overload signatures (no body) | removed |
| `import type …`, `import { type A }`, `export type {…}` | removed (other specifiers kept) |
| `enum E { … }`, `const enum` | lowered (below) |

### Enum lowering

```js
var Color;
(function (Color) {
  Color[Color["Red"] = 0] = "Red";
  Color[Color["Green"] = 2] = "Green";
  Color["Blue"] = "blue";
})(Color || (Color = {}));
```

- Members with no initialiser are numbered **positionally** (`0, 1, 2, …`);
  tsc instead continues from the last numeric value. This is a documented
  simplification.
- Only string **literal** initialisers produce the non-reverse-mapped form.
- `const enum` is lowered exactly like `enum` (swcmini does not inline member
  accesses); `declare enum` is erased.
- The lowering is built as AST nodes (not text), so codegen stays the single
  source of printing policy.

## 7. Codegen policy

- Indentation: 2 spaces per level (`CodegenOptions::indent_width`).
- One statement per line; function/if/for/while bodies are always multi-line
  (except empty bodies, printed as `{}`).
- **Semicolons**: emitted after expression statements, declarations,
  `return`, `throw`, `break`, `continue`, imports, `export {…}` /
  `export default <expr>` and `do…while`. **Not** emitted after block-bodied
  statements (`function`, `if`, `for`, `while`, `export function`, …).
  `export default function f() {}` therefore prints without a trailing `;`.
- Comments and blank lines are **not** preserved.
- Parentheses are emitted only where precedence requires them, so
  `emit(parse(output)) == output` for every output (tested).
- Redundant parentheses in the source are dropped (`(1)` prints as `1`).
- Strings are re-quoted with `"` and re-escaped; numbers keep their source
  text (`0xFF`, `1_000`, `123n` stay as written).
- Object literals print on one line unless they contain a method/accessor,
  in which case each property is on its own line.
- Arrow parameters are always parenthesised (`(x) => x`, even for one param).
- Unary operators: word forms take a space (`typeof x`), symbolic forms do
  not (`-x`). A nested symbolic unary is parenthesised (`-(-1)`).
- `new A()` keeps its `()`; `new A` (source without parens) prints as `new A`.
- Trailing commas in arrays/objects are not preserved (they are semantically
  irrelevant).
- Implementation note: expression printing and expression rewriting are
  **iterative** (explicit worklists) because flat chains can be arbitrarily
  long; statement printing/rewriting recurses but is bounded by §4's nesting
  limit.

## 8. Error behaviour

`compile` returns `Err(Diagnostic)` for any lexical or syntactic error; no
partial output is produced. There is no error recovery.

## 9. Acceptance tests

`cargo test` runs six integration suites plus one doc-test (see README for
the current counts — 80 tests at the time of writing):

- `normal` — golden JavaScript output for every supported TypeScript feature.
- `parse_spans` — spans, line/column computation, AST shapes.
- `errors` — each diagnostic kind with its code and exact position.
- `boundary` — empty/comment-only/BOM/CRLF/Unicode inputs, huge inputs,
  nesting just inside and just outside the limit, long flat chains.
- `roundtrip` — `compile` is idempotent, the output is type-free, and
  `erase + emit == compile` over a corpus.
- `sample` — a realistic module end to end, plus the documented
  "classes are out of scope" error.
