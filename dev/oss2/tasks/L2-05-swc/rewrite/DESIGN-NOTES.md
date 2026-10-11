# DESIGN-NOTES — swcmini (Facet W, clean-room rewrite)

## Provenance & clean-room discipline

- **This crate is a clean-room reimplementation.** It is *inspired by* SWC's
  public design (lexer → parser with spans → transform passes → es-printer-style
  codegen → positioned diagnostics) but was written from scratch. No SWC
  source was read, consulted, or copied at any point.
- **Upstream reference material was deliberately not opened.** A read-only
  SWC clone exists elsewhere in this repo's temp area, but this agent did not
  open, grep, or transcribe from it. All design decisions below come from
  public language specifications and independent reasoning.
- **Authoritative inputs used** (all public, specification-level):
  - *TypeScript Handbook* — type-erasure semantics, the enum emit shape,
    type-only imports/exports, definite-assignment assertions, `as const`.
  - *ECMAScript Language Specification* (ECMA-262) — operator precedence and
    associativity, ASI rules, string escape syntax, automatic semicolon
    insertion behaviour, `new` with/without arguments.
  - SWC's *published* architecture descriptions (crate list, "parser /
    transforms / codegen / sourcemap" pipeline shape) as general background
    only — no code.
- Design goals: small, dependency-free, testable, and honest about limits.

## Architecture decisions

**1. Fail-fast parsing, no recovery.** SWC is designed for interactive use and
does error recovery. For a teaching crate the simpler contract — first error
with a span, no partial AST — is easier to specify and test. The cost is that
one syntax error hides later ones.

**2. Positions as (byte, line, column) with character columns.** Columns count
Unicode scalar values so diagnostics on lines with multi-byte characters point
at the right place. A single `LineIndex` computes positions, so every span in
the crate is consistent.

**3. Types are parsed, then thrown away.** The parser builds a real type
grammar (references, unions, intersections, function types, object types,
`keyof`, indexed access, `typeof`) so that type-bearing source is *parsed
correctly* rather than skipped as an opaque blob; the transform then deletes
all of it. Keeping types in the AST (rather than skipping them in the lexer)
means the parser's spans stay faithful to the source.

**4. Enum lowering builds AST, not text.** `enum E { … }` becomes
`var E; (function (E) { … })(E || (E = {}));` assembled from AST nodes so the
printer remains the only place that decides formatting. The shape is the
long-standing TypeScript emit; the numbering rule (positional) is a
simplification, documented in SPEC.md.

**5. Precedence-correct parens, no pretty printer.** The printer emits
parentheses only where precedence demands. That makes the output a fixed
point (`emit(parse(output)) == output`), which is what the round-trip tests
assert. The price is that the printer cannot beautify; it only needs to be
correct and deterministic.

**6. Iterative expression walking everywhere.** A first implementation
recursed over expressions and **overflowed the stack** on a 2000-term sum.
The parser accepts arbitrarily long *flat* chains (`a + b + c + …`,
`a.b.c…`, `x!!!`, `a = b = c = …`), which produce unbounded recursion depth in
a naïve walk. The fix: the parser's binary loop is iterative for equal
precedence (the recursive right-operand call is bounded by the ~14 distinct
precedence levels), and both the transform's rewriter and the code generator
use explicit worklists. Statement walking still recurses, but statement
nesting is bounded by the parser's own `MAX_DEPTH` (192).

**7. Worklist-based rewriter.** The transform's `erase_expr` is a small
abstract machine (`Task::Eval` + rebuild markers over a value stack) instead
of a recursive function. This is the same pattern used by the printer, keeps
every expression kind O(1) stack, and made the "expression bodies of arrows,
parameter defaults and object values" cases uniform.

**8. One honest bug worth recording.** During development the transform
collapsed `new A()` (empty argument list) into `new A`, because the arity
marker used `0` for both "no parens" and "empty parens". It now carries
`Option<usize>` and the boundary test `new A();` vs `new A;` pins both forms.

## Codegen specifics that were chosen (and documented)

- Semicolons after every statement that needs one, never after a
  block-bodied statement; `export default function` prints without `;`.
- Two-space indent, no comment/blank-line preservation, one-line object
  literals unless they contain methods/accessors.
- Strings are decoded at lex time and re-escaped at print time, so
  `"a\nb"` round-trips exactly.
- Arrows always print parenthesised parameters (deterministic, cheap).

## Testing

`cargo test` passes with **80 tests** (79 integration + 1 doc-test) and no
compiler warnings, across six suites: `normal` (30), `boundary` (17),
`errors` (15), `parse_spans` (12), `roundtrip` (3), `sample` (2).

Test failures found and fixed by the suite during development (all real bugs
in the implementation, not in the tests): missing `:` consumption after named
type-level parameters; `>>` splitting for nested generics; missing arrow
detection when a return type sits between `)` and `=>`; `const enum`
mis-dispatch; `import d, * as ns` support; `??=`/`&&=`/`||=` lexing; missing
space in anonymous function expressions; `else` indentation; `declare`
variable erasure; string escape double-encoding; the two stack overflows
above.

## Known limitations / future work

- No classes, generators, decorators, template literals, regex literals,
  destructuring, comma expressions, or labels.
- No type checking: `as` is erased without validating anything.
- Enum auto-numbering is positional (tsc continues from the last numeric
  value); `const enum` is not inlined.
- Errors are fail-fast with no recovery; one error per run.
- The printer is naive: no comment preservation, no blank-line preservation,
  no line-width limits.
- No source maps, no module resolution, no CLI/bindings.
