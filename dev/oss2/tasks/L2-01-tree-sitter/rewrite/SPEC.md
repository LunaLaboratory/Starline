# tsmini — Specification

`tsmini` ("tree-sitter mini") is a small, dependency-free, **clean-room**
incremental parsing toolkit written in Rust. It is inspired by tree-sitter's
public architecture but is **not** tree-sitter-compatible and contains no
upstream tree-sitter code. See `DESIGN-NOTES.md`.

This document specifies the observable behaviour of the crate.

## 1. Pipeline

```
grammar JSON ──▶ Grammar ──(FIRST/FOLLOW, LR(0))──▶ SLR(1) table
                     │                              └─▶ LALR(1) table  (used by parser)
                     └──▶ Lexer (regex per terminal) ──▶ tokens (byte spans)
                                                        ▶ Parser (table-driven) ──▶ CST (Node tree)
                                                                                     ▶ error recovery + ERROR nodes
                                                                             ──▶ incremental reparse with node reuse
```

## 2. Grammar format (JSON)

A grammar is a JSON object:

```json
{
  "name": "json-subset",
  "start": "document",
  "tokens":  [ {"name": "NUMBER", "regex": "-?[0-9]+(\\.[0-9]+)?"} , ... ]
             | { "NAME": "regex", ... },
  "extras":  ["WHITESPACE"],
  "named_tokens": ["STRING", "NUMBER"],
  "rules": {
     "document": [ ["value"] ],
     "value":     [ ["object"], ["array"], ["STRING"], ["NUMBER"] ],
     "object":    [ ["LBRACE", "members", "RBRACE"], ["LBRACE", "RBRACE"] ]
  }
}
```

Rules:

- `tokens`: array of `{name, regex}` OR an object `{name: regex}`. Terminals are
  resolved from here. A symbol in a production is a **terminal** if it names a
  token, otherwise it must name a **nonterminal** (a key of `rules`); anything
  else is a load error.
- `rules`: maps a nonterminal to a list of alternatives; each alternative is a
  list of symbol names (a production). Alternatives with zero symbols denote an
  epsilon production.
- `start`: the start nonterminal. Loader augments with `S' -> start` as
  `productions[0]` (accept on end-of-input).
- `extras`: tokens recognised by the lexer but omitted from the tree
  (whitespace, comments).
- `named_tokens`: tokens surfaced as *named* leaves. All other tokens are
  anonymous structural leaves.

Loading errors (unknown symbol, bad structure, missing `start`, duplicate token)
are reported as `Err(String)`.

Named conflicts / resolution: grammar loading performs no LR analysis; the
automaton is built lazily by `Grammar::slr_table()` / `Grammar::lalr_table()`.

## 3. Regex engine (`regex` module)

Byte-based Thompson NFA with **leftmost-longest** (POSIX) matching. Supported
syntax: literals; `.` (any byte); `[...]`, `[^...]`, ranges `a-z`; shorthands
`\d \D \w \W \s \S`; `\xHH`, `\n \t \r`; groups `(...)`; alternation `|`;
postfix `* + ?`; anchors `^` (start of input) `$` (end of input).

Guarantees:

- `Regex::longest_match(src, start)` returns the byte end of the longest match
  starting exactly at `start`, or `None`.
- Matching is **linear** in input length for a fixed pattern (no backtracking),
  so patterns like `(a+)+b` cannot cause catastrophic blow-up.
- A zero-width match is reported as `Some(start)`. The lexer rejects zero-width
  matches (treats them as "no match"), so every token is at least one byte.
- Operates on bytes, so UTF-8 inside classes like `"[^"]*"` works and spans are
  exact byte offsets.

## 4. Lexer (`lexer` module)

- At each position, tries every token rule and picks the **longest** match; ties
  break toward the **earliest-declared** rule.
- Tokens listed in `extras` are recognised but dropped from the output stream.
- On failure, `tokenize` returns `LexError { pos, .. }` at the first unmatched
  byte. The parser internally uses a best-effort scan that records a lexical
  error and skips one byte, so parsing can still produce a partial tree.
- `Token { terminal: usize, span: Span }`; spans are half-open byte ranges.
- The synthetic end-of-input token uses terminal index `n_terminals` (the `End`
  column) at `span == [len, len]`.

## 5. CST (`cst` module)

```rust
Span { start: usize, end: usize }         // half-open byte range
enum NodeKind { Rule(String), Terminal(String), Error }
Node { kind, span, named: bool, children: Vec<Rc<Node>> }
```

- Leaves are terminals (or `ERROR`); interior nodes are rules.
- `named` is `true` for grammar rules and `named_tokens`; `false` for
  anonymous structural tokens (e.g. `[`, `,`).
- Helpers: `text(src)`, `named_children()`, `named_child(name)`, `descend()`
  (pre-order), `to_sexpr()`.
- Nodes are immutable and `Rc`-shared so unchanged subtrees can be reused.
- `Node::to_sexpr()` prints the full tree including anonymous tokens
  (e.g. `(document (value (array LBRACK ... RBRACK)))`); leaves print as bare
  names.

## 6. Parse tables (`grammar` module)

- `compute_sets()` → nullable, FIRST, FOLLOW sets (FIRST/FOLLOW use the sentinel
  `n_terminals` for end-of-input).
- `slr_table()` → SLR(1) action/goto table; reduce actions keyed by FOLLOW.
- `lalr_table()` → LALR(1) table built by constructing the LR(1) automaton and
  merging states with identical LR(0) cores. **This is what the parser uses.**
- `Action { Error, Shift(state), Reduce(prod), Accept }`; `End` is column
  `n_terminals`.
- Conflicts are detected and collected in `ParseTable::conflicts` (empty for the
  bundled grammar, which is both SLR(1) and LALR(1)).

The bundled JSON-subset grammar produces 27 states and zero conflicts under both
SLR(1) and LALR(1).

## 7. Parser and error recovery (`parser` module)

- Standard table-driven LR parse; reduce pops `|rhs|` fragments, builds a rule
  node whose span covers its children, pushes it across GOTO.
- **Error recovery** is panic-mode and bounded:
  - On an unexpected token (no action), record a `SyntaxError { span, message }`.
  - Skip input tokens until the current stack state can shift again, or EOF.
  - When the parser can neither consume nor shift, it stops and returns a
    partial tree wrapped so it still spans the whole input.
- Skipped/unexpected regions are spliced back into the CST as `ERROR` nodes by
  span containment (deepest containing node gets the `ERROR` child, in span
  order).
- `ParseStats { tokens, nodes_built, nodes_reused, lex_errors }`.

This is a simplification of tree-sitter's error-cost automaton; recovery is
greedy and single-state (it does not pop the stack to recover).

## 8. Incremental parsing (`incremental` module)

```rust
Edit { start_byte, old_end_byte, new_end_byte }
Tree { src: Vec<u8>, root: Rc<Node>, stats }
```

- `Edit::replace(start, old_end, new_len)` describes a replacement in old-source
  coordinates; `delta = new_end - old_end`.
- `Tree::edited(edit, new_text, ..)` splices the new text over
  `src[start..old_end]`, reparses `new_src`, and reuses nodes.
- **Reuse model (prefix reuse):** every node strictly *before* the edit keeps the
  exact same byte span and bytes, so it is shared by `Rc` identity. The edited
  region and everything after it are rebuilt with correct shifted spans. (A
  shifted node cannot be shared by identity because its `Rc` carries the old
  span; this is the safe, correct strategy.)
- `ParseStats.nodes_reused` counts reused leaves+rules; a fresh parse reports
  `nodes_reused == 0`.

## 9. Bundled toy grammar

`grammar_json::json_subset()` returns a JSON-subset grammar (objects, arrays,
strings, numbers, `true`/`false`/`null`, whitespace as an extra). It is embedded
as a `const` string and parsed with the crate's own JSON reader — the crate has
**zero third-party dependencies**.

## 10. Acceptance tests

`cargo test` runs six integration suites (`tests/`) plus a doc-test:

- `lexer_regex` — regex engine + lexer longest-match/extras/errors.
- `grammar_tables` — SLR/LALR construction, FIRST/FOLLOW, no conflicts.
- `parse_basic` — CST shape, byte spans, named/anonymous, nesting.
- `error_recovery` — stray tokens, missing tokens, trailing garbage, lex garbage.
- `incremental` — edit-driven reparse, node reuse identity.
- `boundary` — empty input, whitespace-only, deep nesting, large flat inputs,
  regex linearity.
