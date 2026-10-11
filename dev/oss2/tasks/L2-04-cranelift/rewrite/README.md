# cranemin

A **tiny, self-contained x86-64 code generator** written from scratch in Rust.
It takes a small toy language (or its own IR text form), builds SSA, does a
simple instruction selection, a linear-scan register allocation with spilling,
a peephole pass, and prints **GNU-as compatible AT&T assembly**.

It exists as a *clean-room, educational* study of how a small JIT/AOT backend
is put together. The shape of the pipeline mirrors what Cranelift does
(structured IR with block parameters → selection → register allocation → emit),
but nothing here is a port of Cranelift code; see `DESIGN-NOTES.md`.

## What it is not

* not a production compiler, not a fork of Cranelift, not affiliated with the
  Bytecode Alliance;
* not ISLE-based, no backtracking register allocator, no wasm frontend,
  no SIMD, no tail calls, no multiple targets, no JIT, no garbage collector,
  no optimizer beyond one peephole pass.

## Quick start

```sh
cd rewrite
cargo build                 # builds the library and the CLI
cargo test                  # 58 tests, see "Tests" below
```

Compile a program and print the assembly:

```sh
cargo run --bin cranemin -- examples/fib.cm          # to stdout
cargo run --bin cranemin -- examples/fib.cm -o fib.s # to a file
cargo run --bin cranemin -- examples/fib.cm --stats  # one summary line per function
```

Assemble and run it on Linux (`as` + `ld`; the crate appends a `_start` that
calls `main` and exits with its return value):

```sh
cargo run --bin cranemin -- examples/fib.cm -o fib.s
as fib.s -o fib.o
ld fib.o -o fib
./fib ; echo $?        # 55
```

`tests/e2e.rs` does exactly this for every E2E case.

## The language

```text
function fib(n) {
    if (n < 2) { return n; }
    return fib(n - 1) + fib(n - 2);
}

function main() {
    let mut s = 0;
    let mut i = 1;
    while (i <= 10) { s = s + i; i = i + 1; }
    store(3, s);            // write cmem[3]
    return load(3) + 0;     // read it back
}
```

* one value type only: `i64` (booleans are `i64` holding `0` or `1`);
* `let name = expr;` declares, `name = expr;` assigns, `return expr;` returns;
  a missing `return` returns `0`;
* `if (cond) { … } else { … }` and `while (cond) { … }`; `{ … }` is a block;
* `+ - * / %`, `== != < <= > >=`, `&& ||`, unary `-` and `!`;
* `load(i)` / `store(i, v)` address `cmem`, a static `i64` array of 65536 bytes
  that the emitted file declares in `.bss`;
* `// line` and `/* block */` comments; `#` starts a comment too, so IR text and
  toy source share one lexer;
* recursion works (System V argument registers, callee-saved frame).

Two deliberate simplifications, both visible in the emitted code:

* `&&` and `||` **do not short-circuit** — both sides are evaluated;
* a `let` inside a branch is a fresh binding that dies with the branch.

## Using it as a library

```rust
use cranemin::{compile_to_asm, Options};

let asm = compile_to_asm(
    "function fib(n){ if (n < 2) { return n; } return fib(n-1) + fib(n-2); }",
    &Options::default(),
).unwrap();
assert!(asm.contains("call fib"));
```

Every stage is public, so a caller can stop after any of them:

| stage | entry point | output |
|-------|-------------|--------|
| front end | `parser::parse_program` | `ast::Program` |
| SSA | `ssa::build` | `ir::Function` |
| selection | `isel::select` | `Vec<isel::VInst>` |
| register allocation | `regalloc::allocate` | `regalloc::Allocated` |
| peephole | `peephole::optimize` | `Vec<regalloc::MInst>` |
| emit | `emit::emit_program` | `.s` text |

`cranemin::compile_source` / `compile_ir_text` return a `Compilation` per
function that carries the IR, the IR text, both instruction lists, the final
assembly and the spill count, which is what the tests inspect.

### Command line

```
usage: cranemin <input.cm|input.clif> [-o out.s] [--no-peephole] [--ir] [--stats]

  -o FILE      write the assembly here (default: stdout)
  --no-peephole
               skip the peephole pass (useful to compare code sizes)
  --ir         parse the input as IR text instead of toy source
               (also selected by a `.clif` / `.ir` extension)
  --emit-ir    print the IR text form next to the assembly
  --stats      print one ; comment per function (blocks, instructions, spills)
```

## Limits (read before trusting the output)

* only `i64` exists, and only signed arithmetic/division (`idivq`, `cqto`);
* the allocator pool is **five callee-saved registers** (`%rbx`, `%r12`–`%r15`),
  `%rbp` is always the frame pointer and `%r10`/`%r11` are scratch. Six
  simultaneously live values therefore spill — that is a design choice, not a
  bug; see `SPEC.md`;
* no constant folding, no copy propagation, no liveness beyond per-value
  intervals, no scheduling, no inlining;
* `load`/`store` reach the single object `cmem` — there are no pointers, no
  arrays of other types, and no bounds checks;
* at most 6 function arguments (System V);
* stack alignment is maintained at `call`s but there is no red zone use.

## Tests

`cargo test` in WSL Ubuntu 24.04 (rustc 1.99.0, GNU as 2.42):

| file | tests | what it covers |
|------|-------|----------------|
| `tests/regalloc.rs` | 8 | pool contents, a spill case (6, 7, 8 live values), register reuse, use-before-def, output invariant |
| `tests/peephole.rs` | 14 | one test per rule, non-matching pairs, composition to a fixed point, real pipeline gets shorter |
| `tests/ssa.rs` | 18 | entry parameters, `if`/`while` joins, shadowing, single definition, round-trip, error cases |
| `tests/ir_roundtrip.rs` | 8 | hand-written IR text round-trips, malformed input, opcode/condition tables |
| `tests/e2e.rs` | 9 | assemble with `as`, link with `ld`, run, check the exit status — `fib(10) == 55`, loops, `load`/`store`, div/rem, `&&`/`||`, an 8-live-value spill program |
| doc-test | 1 | the README example compiles |

The E2E cases **skip** (and print `SKIP:`) when `as` or `ld` is missing, so the
suite runs on machines without a binutils toolchain; on this machine both are
present and all nine cases execute for real.

## Layout

```
rewrite/
  Cargo.toml          crate + CLI targets
  src/
    lib.rs            pipeline and the public API
    main.rs           CLI
    lexer.rs          tokens (shared by the toy parser and the IR reader)
    parser.rs         toy language -> AST
    ast.rs            AST + the name-analysis helpers SSA uses
    ir.rs             SSA IR: blocks, block parameters, instructions, text form
    ssa.rs            AST -> SSA
    isel.rs           virtual registers, instructions, instruction selection
    regalloc.rs       linear-scan allocation, spill slots, MInst
    peephole.rs       post-allocation rewrites
    emit.rs           GNU-as AT&T text, prologue/epilogue, .bss object
  tests/              see above
  examples/           .cm toy sources and a hand-written .clif IR file
  SPEC.md             design: IR, ABI, frame, allocator, peephole rules
  DESIGN-NOTES.md     references actually consulted + clean-room statement
  LICENSE             MIT, own-implementation statement
```

## Licence

MIT, see `LICENSE`. The `LICENSE` file also states explicitly that this is an
independent implementation and lists which public references were used.
