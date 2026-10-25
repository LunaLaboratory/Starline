# llvmmini

A clean-room, miniature re-implementation of the *shape* of LLVM as a compiler
middle-end, in Rust, with **zero dependencies**.

`llvmmini` takes a small source language (`kal`, the Kaleidoscope tutorial
language stripped to essentials), lowers it to an in-memory SSA IR that uses
**basic block arguments instead of PHI nodes**, runs optimisation passes over
it, verifies it structurally, and interprets it — at both the AST and IR level,
so the compiler is checked against itself.

It is **not LLVM**. Nothing here produces LLVM bitcode, machine code, or
anything `llvm-as` would accept.

```
source ──lex──> parse ──codegen──> IR ──verify──> passes ──verify──> emit (text)
                                          │
                                          └────> interpreter
```

## What it is for

* Learning how an SSA IR, a phi-free merge convention, a pass manager, a
  dominator-based verifier, and a differential test between two interpreters
  actually fit together.
* Evaluating the LLVM middle-end's *design* without touching its 3M lines of
  C++.

See [`DESIGN-NOTES.md`](DESIGN-NOTES.md) for where each design decision came
from (including what was and was not consulted in `llvm-project`), and
[`SPEC.md`](SPEC.md) for the exact language grammar and IR semantics.

## Build and test

```sh
cargo build
cargo test          # 273 tests, no external crates, no network
```

The crate has no dependencies and no build script, so it works fully offline.

## Quick tour

```sh
# Run a program: the value of the last top-level expression is printed.
cargo run -- -e 'var x = 2, y = 3 in x * y + 1;'
# => 7

# Look at the IR before and after optimisation.
cargo run -- --ir examples/fib.kal

# Just the IR.
cargo run -- --emit-only examples/fib.kal

# Skip the optimiser.
cargo run -- --no-opt --ir examples/fib.kal
```

`fib(15)` after optimisation:

```text
define i64 @fib(i64 %v0) {

entry:
  %v1 = icmp slt i64 %v0, 2
  br i1 %v1, label %then, label %else

then:
  br label %ifcont(i64 %v0)

else:
  %v4 = sub i64 %v0, 1
  %v5 = call i64 @fib(i64 %v4)
  %v6 = sub i64 %v0, 2
  %v7 = call i64 @fib(i64 %v6)
  %v8 = add i64 %v5, %v7
  br label %ifcont(i64 %v8)

ifcont(i64 %v3):
  ret i64 %v3
}
```

Note `ifcont(i64 %v3)` — the merge value arrives as a **block argument** passed
along each `br`, never as a `phi`. That is the central design choice of this
crate: on a straight-line lowering, block arguments let the builder construct
SSA directly and make PHI placement and SSA renaming unnecessary.

## The pipeline in more detail

| Stage | Module | What it does |
|---|---|---|
| Lexer | [`src/lexer.rs`](src/lexer.rs) | Tokenises `kal`; rejects any byte outside a fixed ASCII set |
| Parser | [`src/parser.rs`](src/parser.rs) | Recursive descent with precedence climbing; one line-numbered error per failure |
| Codegen | [`src/codegen.rs`](src/codegen.rs) | AST to SSA IR, block arguments for merges, no alloca, no mem2reg |
| IR | [`src/ir.rs`](src/ir.rs) | `Value`/`Block`/`Function`/`Module`/`Inst`, one flat `Kind` opcode enum |
| Verifier | [`src/verifier.rs`](src/verifier.rs) | Structural checks plus full dominance-based use-def validation |
| Passes | [`src/passes.rs`](src/passes.rs) | Constant folding, algebraic simplification, dead code elimination |
| Pass manager | [`src/passmgr.rs`](src/passmgr.rs) | Named pipeline, reports, and fixpoint iteration |
| Interpreter | [`src/interp.rs`](src/interp.rs) | AST-level and IR-level tree walkers that must agree |
| Emitter | [`src/emit.rs`](src/emit.rs) | LLVM-IR-*style* text printer (no compatibility claim) |

### Optimisation passes

`constfold` → `simplify` → `dce`, run to a fixpoint. Iteration matters: one
sweep folds only the innermost operation of a constant chain, so
`1 + 2 * 3 - 4` needs three passes. `run_to_fixpoint` has an explicit iteration
cap so it always terminates.

`simplify` covers `x+0`, `0+x`, `x-0`, `x-x`, `x*1`, `1*x`, `x*0`, `0*x`, `x/1`,
`x rem 1`, `x<x`-style comparisons, and — the interesting one — collapsing
`icmp ne (icmp P a b), 0` back to `icmp P a b`, which removes the redundant
comparison that `if` emits.

### Verifier

Beyond the obvious terminator and branch-arity checks, the verifier computes
real dominator sets and rejects any use whose definition does not dominate it
(including the intra-block "used before defined" case). Two bugs in this crate
were caught by exactly those tests: a dominator computation initialised from the
empty set instead of the universal set, and a predecessor lookup that panicked
on an out-of-range branch target.

## Interpreter agreement

`cargo test` runs every corpus program on three paths — the AST interpreter,
the IR interpreter before optimisation, and the IR interpreter after
optimisation — and asserts all three agree. This is what makes the passes
trustworthy: a mis-applied rewrite shows up as a value mismatch, not as a
surprise.

Both interpreters share one `Limits` value, one error vocabulary, and
`i64::wrapping_*` arithmetic everywhere, so "agrees" means bit-for-bit identical.
The default call depth of 256 is measured: `cargo test` runs tests on ~2 MiB
threads, and these recursive walkers overflow that stack past 512 frames.

## Scope

In scope: the language, the IR, block arguments, three optimisation passes, a
verifier subset, two interpreters, an LLVM-IR-style text printer, and tests.

Out of scope (deliberately, and documented in `SPEC.md`):

* code generation — that is `projects/software/oss2/tasks/L2-04-cranelift`'s job, not this
  one's;
* bitcode and JIT;
* first-class functions (functions are called by name only, so `f(g(x))` is
  not expressible — which is also why the parser does not need to distinguish a
  variable from a function reference);
* loops with dynamic step bounds that terminate (the step budget turns a
  step-zero loop into a clean error, not a hang);
* memory: `var` is single-assignment and compiles to plain SSA values.

## Licence

`MIT OR Apache-2.0`, matching `lib/`'s upstream parent project. See
[`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE).
This is a clean-room rewrite: no LLVM source was copied.

## Layout

```
rewrite/
  Cargo.toml        no dependencies
  SPEC.md           grammar and IR semantics
  DESIGN-NOTES.md   design decisions and what was consulted
  README.md         this file
  LICENSE-MIT / LICENSE-APACHE
  src/
    lib.rs          crate root and public re-exports
    lexer.rs  ast.rs  parser.rs
    ir.rs           the in-memory IR
    codegen.rs      AST -> SSA IR
    verifier.rs     structural + dominance verification
    passes.rs       constfold / simplify / dce
    passmgr.rs      pipeline runner with fixpoint
    interp.rs       AST and IR interpreters
    emit.rs         text printer
    driver.rs       one-call facade
    main.rs         CLI
  tests/            11 integration test files + shared helpers
  examples/         example .kal programs
```
