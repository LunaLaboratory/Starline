# oxcmini — SPEC (design document)

`oxcmini` is a clean-room study implementation of a JavaScript toolchain: bump
arena + parser subset + minimal semantic pass + three lint rules. This document
records the design decisions behind `src/`. See `README.md` for the user-facing
view and `DESIGN-NOTES.md` for what was consulted while writing it.

## 1. Bump arena allocator (`src/arena.rs`)

### 1.1 Model

An `Arena` owns a list of chunks. Each chunk is one allocation obtained from the
global allocator with `std::alloc::alloc` and described by a `Layout`, so
releasing it needs no bookkeeping beyond the layout itself. A *cursor* and an
*end* pointer describe the chunk currently being filled.

```
Arena
 ├─ chunks: Vec<Chunk>        // every chunk, the last one is active
 ├─ cursor: *mut u8           // next free byte in the active chunk
 └─ end: *mut u8              // one past the last usable byte
```

`alloc_layout(layout)`:

1. Zero-sized requests return an aligned, non-null, dangling pointer
   (`layout.align() as *mut u8`); no bytes are ever touched through it.
2. Requests of at least `LARGE_ALLOC_THRESHOLD` (512 KiB) get a **dedicated
   chunk** of their own and do not disturb the active chunk. This is the
   "large allocation splits the chunking" rule: one huge node cannot waste a
   whole 8 KiB chunk that hundreds of small nodes would otherwise share.
3. Otherwise the value is carved out of the active chunk after aligning the
   cursor up to `layout.align()`.
4. If it does not fit, a new chunk is created ("chunk splitting"): capacity is
   the previous chunk's capacity doubled, clamped to
   `[DEFAULT_CHUNK_SIZE, LARGE_ALLOC_THRESHOLD]` (geometric growth, so a long
   input amortises chunk creation), and never smaller than the request plus the
   worst-case alignment padding.

Bulk free happens in `Inner::free_all`, used by both `Drop for Arena` and
`Arena::reset`: one `dealloc` per chunk, no per-value bookkeeping. Values with
destructors are *not* run when the arena is dropped — a documented, deliberate
consequence of the arena model (the crate only stores `Copy`/`Clone`-style data
such as AST nodes and strings).

Alignment policy: chunks are allocated with `max(requested align, CHUNK_ALIGN)`
where `CHUNK_ALIGN` is 16. A request whose alignment exceeds the active chunk's
alignment cannot be satisfied in it, so the active chunk is *sealed* (cursor =
end) and the next allocation starts a better aligned chunk. This keeps the
common case to a single `align_up` + compare instead of a fallback path.

### 1.2 Unsafe inventory

Every `unsafe` block in the crate, with its justification:

| Location | Operation | Why it is sound |
| --- | --- | --- |
| `Arena::alloc_layout` → `Chunk::new` | `std::alloc::alloc(layout)` | The layout has non-zero size (`cap >= MIN`) and a power-of-two alignment, and the result is checked against null before use. |
| `Arena::alloc_layout` | pointer arithmetic on `chunk_ptr + cap` | `cap` is the chunk's own capacity, so the result is one past the end of the same allocation — no out-of-bounds pointer is formed. |
| `Arena::alloc` | `ptr::write(ptr, value)`, then `&mut *ptr` | `alloc_layout` returned uniquely owned storage of `size_of::<T>()` bytes with at least `align_of::<T>()`; it is handed out exactly once. |
| `Arena::alloc_slice` | `ptr::write` per element, `slice::from_raw_parts` | `i < len` and the destination has room for `len` elements; the memory is fully initialised before the slice is created. |
| `Arena::alloc_str` | `ptr::copy_nonoverlapping`, `str::from_utf8_unchecked` | Both buffers are `bytes.len()` bytes and cannot overlap (fresh arena memory); the source was valid UTF-8, so the copy is too. |
| `free_chunk` | `std::alloc::dealloc` | The chunk was allocated with exactly `chunk.layout` and ownership has moved into the function, so it cannot be freed twice. |

There is no `unsafe impl`, no `transmute`, no raw pointer stored across calls,
and no aliasing of two live `&mut` references: the arena is `!Sync` (it holds
`UnsafeCell`) and `!Send` (it holds raw pointers), so it can never be shared
across threads.

### 1.3 Public API

`new`, `with_capacity`, `alloc<T>`, `alloc_str`, `alloc_slice<T: Clone>`,
`alloc_iter`, `alloc_layout` (raw), `chunk_count`, `capacity`, `allocated_bytes`,
`chunk_sizes` (introspection for tests), `reset`.

## 2. Lexer (`src/lexer.rs``)

A single-pass character scanner that materialises **all** tokens into a `Vec`
(terminated by an `Eof` token). Materialising everything lets the parser look
ahead arbitrarily far, which is what makes arrow-function recognition a simple
checkpoint/rollback instead of a streaming state machine.

* `Span { start, end, line, col }`: byte range plus 1-based line and column;
  the column counts **characters**, not bytes, so non-ASCII identifiers shift
  the column by one.
* Every token records `newline_before`, which the parser uses for the
  restricted productions (no line terminator after `return`/`break`/`continue`,
  and for semicolon insertion).
* Numbers: decimal, `0x`, `0o`, `0b`, `_` separators, exponents. A `.` is part
  of a number only when a digit follows it, so `1.toString()` still lexes as
  three tokens. `BigInt` (`123n`) is rejected.
* Strings: `'`/`"` with `\n \t \r \b \f \v \0 \xNN \uNNNN \u{...}` escapes and
  escaped line terminators. Template literals are accepted **only** without
  `${...}` substitutions; anything else is an error.
* Punctuation is matched longest-first from a table, so `===` wins over `==`.

## 3. AST (`src/ast.rs`)

Nodes hold `&'a T` references into the arena instead of `Box`. Two reasons:

1. `Box` would route every node through the global allocator, defeating the
   arena;
2. a reference keeps the `Expr`/`Stmt` enums small (a tag plus a few words),
   which matters because the parser copies values into the arena by value.

`Stmt` and `Expr` are `Copy`, so the parser can build a node, move it into the
arena and keep a `&'a` reference to it. Spans are attached to every node; some
nodes (`BinaryExpr`) additionally carry `op_span` so a lint rule can point at
the operator rather than the whole expression.

The `Program` is `&'a [Stmt<'a>]`, so walking the tree is walking a slice —
no allocation, no `Vec` traversal, cache friendly.

## 4. Parser (`src/parser.rs`)

Recursive descent + precedence climbing.

* **Precedence table** (higher binds tighter), matching the ECMAScript
  specification for the supported operators: `??` 1, `||` 2, `&&` 3, `|` 4,
  `^` 5, `&` 6, `==`/`!=`/`===`/`!==` 7, `<`/`>`/`<=`/`>=`/`in`/`instanceof` 8,
  `<<`/`>>`/`>>>` 9, `+`/`-` 10, `*`/`/`/`%` 11, `**` 12 (right associative).
* **Arrow functions**: at the start of every assignment expression the parser
  speculatively tries `x => …`, `(...) => …`, `async x => …` and
  `async (...) => …` by snapshotting the token cursor; on any mismatch the
  cursor is restored and the normal expression path runs. This resolves the
  ambiguity of a leading `(` without lookahead heuristics.
* **Restricted ASI**: a statement may end without `;` when the next token is
  `}`, is `Eof`, or is preceded by a line terminator. `return`/`break`/
  `continue` stop at a line terminator, as the specification requires.
* **`in` handling**: the expression parser takes an `allow_in` flag so a
  `for (…)` head can parse its initialiser without swallowing the `in`.
* **Depth limit**: `MAX_NESTING_DEPTH = 128`. The parser is recursive, so
  deeply nested input would exhaust the stack; instead it reports a normal
  parse error. (Verified by a test: 300 nested parens error, 100 parse.)
* **Errors**: exactly one error is reported per run (first failure), with a span
  and an ASCII message. Unsupported constructs (`for…of`, `await`, `yield`,
  regex, template substitutions, `BigInt`, labels, rest/default parameters,
  computed/private class members) are rejected explicitly rather than being
  quietly mis-parsed.

## 5. Semantic pass (`src/semantic.rs`)

Purpose: answer "which identifiers are declared, and which ones resolve to
nothing?" — the input `no-unused-vars-lite` needs, and a useful diagnostic on
its own.

Two phases per statement list:

1. **Hoisting pass** — collect the declarations of *this* scope:
   * `let`/`const`/`class` → the current scope,
   * `var` → the nearest enclosing function (or global) scope,
   * function declarations → the scope they appear in,
   * and `var`s nested inside blocks/`if`/loops are lifted to the function
     scope (a separate `hoist_vars_only` walk, so function and class
     declarations inside a block keep their block scope).
2. **Resolution pass** — walk the statements, creating a child scope for every
   function body, block, `for` head and class body, and resolving every
   identifier reference against the scope chain.

Rules:

* A reference that resolves increments the symbol's `reads` or `writes`
  counter; a write-only binding is therefore distinguishable from a used one.
  `n++` counts as both.
* Unresolved names that are not in the global list become `Unresolved` entries
  (the "undeclared variable" finding), flagged as a write when they appear as
  an assignment target.
* `typeof x` on an undeclared `x` is legal JavaScript, so it is resolved
  leniently and never reported.
* Globals (`console`, `Math`, `undefined`, …) are pre-declared, mirroring what a
  real linter gets from its `env` settings. The list is overridable through
  `analyze_with_globals`.
* Redeclaring a `let`/`const`/class name in the same scope is reported.
* Class *declarations* bind the name in the enclosing scope; a class
  *expression* additionally binds its own name inside its body for
  self-reference (`BindingKind::ClassName`), which no rule reports as unused.

Not modelled: TDZ, `this`/closure analysis, control flow, per-iteration `let`
bindings, function hoisting across sibling scopes.

## 6. Linter (`src/lint.rs`, `src/walk.rs`)

* `Rule` is a trait: `name()` + `run(&LintContext) -> Vec<Diagnostic>`. Adding a
  rule means implementing the trait and registering it with
  `Linter::with_rule`; the engine is untouched.
* `walk` performs one pre-order traversal of the program, handing every
  statement and every expression to two closures, so no rule can miss a nested
  node and no rule needs its own recursion.
* `Diagnostic { rule, severity, span, message }`; `render()` produces
  `line:col severity message (rule)`. Diagnostics are sorted by span start,
  then rule name.
* `Linter::run(arena, source)` parses, analyses, runs the rules and returns the
  program, the semantic result and the diagnostics; `lint_source` is a
  one-shot convenience wrapper.

Rules:

| Rule | Reports | Options |
| --- | --- | --- |
| `no-debugger` | every `debugger;` statement, including inside nested functions/blocks | — |
| `eqeqeq` | `==` and `!=`, pointing at the operator | `allow_null` keeps `x == null` unreported |
| `no-unused-vars-lite` | bindings with zero reads: `let`/`const`/`var`, function declarations, parameters, class declarations; excluding `_`-prefixed names, the global scope (the file's public surface) and class self-reference bindings | — |

## 7. Tests

`cargo test` runs:

| Target | Tests | Covers |
| --- | --- | --- |
| `src/arena.rs` (unit) | 6 | value round-trip, over-alignment, many allocations, chunk reuse/growth, **bulk free on drop and reset** (counted frees) |
| `tests/arena_tests.rs` | 14 | alignment of every integer width, `repr(align(32/64))` types, mixed alignments, chunking, geometric growth, dedicated large chunks, values across chunk boundaries, `alloc_str`/`alloc_slice`/`alloc_iter`, byte accounting, `with_capacity`, `reset`, drop under load |
| `tests/parser_tests.rs` | 37 | literals, declarations, functions/arrows/async, control flow, classes, operator precedence, unary/update, calls/members/optional chaining/`new`, assignments, array/object literals, spans and char columns, restricted ASI, plus 17 error cases and deep-nesting boundaries |
| `tests/semantic_tests.rs` | 27 | declaration collection, hoisting (`var`, functions, classes), scope chain and shadowing, globals, undeclared detection (reads, writes, nested, `typeof`), read/write counting, unused query, scope kinds, per-statement-kind analysis |
| `tests/lint_tests.rs` | 25 | each rule (positive + negative + nesting + options), diagnostic ordering, rendering, custom rules, output accessors, parse-error propagation |
| doc test | 1 | the crate-level example |

Total: **110 tests**, all passing on rustc 1.99.0 in WSL, with no compiler
warnings.
