# DESIGN-NOTES — how llvmmini was designed

This file records where each design decision came from, what was consulted in
the `llvm-project` reference checkout, and what was derived independently. The
point is that a reader can audit the "clean-room" claim: for every piece of code
here, there is either a public, fair-reference source or a first-principles
justification, and no LLVM source was copied.

## 1. Ground rules observed

* **No LLVM source was copied.** The reference checkout
  `agents/temp/oss2/clones/llvm-project` (sparse checkout at
  `llvm/lib/IR`, `llvm/lib/Analysis`, `llvm/lib/Transforms/Utils`,
  `llvm/include/llvm/IR`, `llvm/docs`) was used to *understand the design* of
  LLVM's IR and verifier, not to transliterate it. Everything in `src/` is
  written from scratch against this document.
* **No git operations** were performed on the clone at any point.
* The Rust code, the grammar, the test suite, and the documentation are original.
* See §6 for what was actually read.

## 2. Why block arguments instead of PHI

The central decision. In LLVM, `if` and `for` merges require `phi` nodes, which
requires:

1. a pre-pass that inserts `alloca`/`load`/`store` for every mutable variable,
2. a mem2reg/SSA-renaming pass that places the phis and rewrites uses,
3. a verifier that checks phi placement against dominance.

That is three extra passes and a rename data structure before any real
optimisation can start.

`llvmmini` instead uses **basic block arguments**: the value is passed along the
branch (`br label %ifcont(i64 %v0)`) and the merge block declares it as an
argument (`ifcont(%v3):`). Consequences:

* Multi-valued, nested, and loop merges all work with no phi placement, because
  the value is simply carried on the control-flow edge.
* The builder creates the merge block eagerly with its argument list, which
  gives SSA **directly**. No alloca, no mem2reg, no renaming — the language has
  no assignment to an existing binding, so a `var` is just a scope entry mapping
  a name to a `Value`.
* The IR has no `phi` opcode at all, which is why `tests/emit.rs` can assert
  `!text.contains("phi")` over the whole corpus.
* Downside, honestly: a body whose final block differs from its first (a nested
  `for` or `if` inside a loop body) makes the enclosing loop emit its back-edge
  into that final block, so blocks get shared between two syntactic roles. The
  IR is still well-formed and the semantics are correct; it just reads less
  like hand-written LLVM.

The consequence for the verifier is that its dominance check becomes the load
bearing structural guarantee: it is what proves the merge convention was
applied correctly. That is why the dominator computation is implemented for
real, and why two bugs were caught there (see §5).

This is also the direction LLVM itself has been moving: block arguments ("phi
nodes on branches") are a long-standing proposal, and the "block arguments"
feature was added to MLIR. The observable text form used here,
`br label %m(i64 %v)` and `m(%v0: i64):`, is the proposal's syntax; it is *not*
accepted by any LLVM tool, which the emitter's documentation says explicitly.

## 3. The language, and why it is this shape

`kal` is the Kaleidoscope tutorial language with:

* `<` as the only comparison (not `>`, `<=`, `==`); "n > 0" is written `0 < n`.
* `i64` instead of `f64`. Deliberate: integer arithmetic is exact, so the
  AST/IR agreement test compares exact values rather than values that happen to
  round the same way, and comparison/constant-folding tables are smaller.
* `var` for lexical single-assignment bindings, which is what makes direct SSA
  construction sound.
* No first-class functions. `f(g(x))` is not expressible. This keeps the parser
  from having to distinguish a variable reference from a function reference,
  which would otherwise require a symbol table during parsing.
* No `%` operator, though `SRem` exists in the IR (modelled because the passes
  and the interpreter are uniform over it, and because it is a natural op for an
  arithmetic IR to have).
* `for` with an optional step. A step of `0` cannot terminate, so the
  interpreters impose a step budget and report `StepBudgetExceeded`; this is
  documented in `SPEC.md` rather than silently clamped.

## 4. The pass manager: why fixpoint is part of the design

Three passes are each a single sweep, but they compose non-trivially:

* `constfold` folding `2 * 3` unblocks folding `1 + 6`, which unblocks `7 - 4`.
  A purely-constant chain of length *n* needs *n* sweeps.
* `simplify` rewriting `%v2 -> %v1` can make the definition of `%v1` dead,
  which only `dce` on a later traversal sees.
* `dce` removing an instruction can expose another fold.

So the manager runs the pipeline repeatedly until no pass reports a change, with
an explicit iteration cap so it terminates even if a future pass is
non-monotonic. `tests/pass_manager.rs` pins both properties: that one sweep does
*not* clean a chain, and that the fixpoint does.

`Pass::run` takes one `&mut Function` and nothing else. That is a real
restriction (no interprocedural passes) and it is the reason the manager can
hand out `&mut Function` without fighting the borrow checker. Documented rather
than papered over.

## 5. Bugs this crate's own tests caught

These are the failures that were fixed *during* this rewrite, recorded because
they show the test suite doing its job. All are regression-tested now.

1. **Dominator initialisation.** `dominators()` initialised non-entry blocks
   from the *empty* set. The empty set satisfies
   `dom[b] = (∩ preds) ∪ {b}`, so the iteration converged to a dominator relation
   far too small, and the verifier rejected valid IR produced by nested loops
   — `tests/verifier.rs` found it on
   `for i = 0, n, 1 in for j = 0, i, 1 in j`. The fix is the standard
   universal-set initialisation. The reason this is worth writing down: the
   algorithm "looks right" and the tests only catch it because the corpus
   contains a genuinely nested loop, which is exactly the case where dominance
   is non-trivial.
2. **Chained rewrites in nondeterministic order.** `%v1 = mul %v0, 1` rewrites
   to `%v0`, and `%v2 = add %v1, 0` rewrites to `%v1`. Applied in `HashMap`
   order, `%v3 = add %v1, %v2` could come out as `add %v0, %v1`, reintroducing
   the now-deleted `%v1`. The interpreters then reported `unknown variable %v1`.
   `tests/simplify.rs::chained_rewrites_do_not_reintroduce_a_deleted_value` is
   the regression test; the fix resolves each substitution chain to its end
   before applying.
3. **A verifier that panicked.** `rejects_a_branch_to_an_invalid_block` built a
   `br` to block 9 in a one-block function. `predecessors()` indexed
   `preds[s]` and panicked, so the verifier could not run at all on malformed
   IR. Fixed by skipping out-of-range targets; a verifier must never crash on
   the input it is supposed to reject.
4. **Duplicate value ids were invisible.** Duplicate detection collected ids via
   `def_sites()`, a `HashMap` keyed by id, which silently collapsed duplicates.
   Fixed by iterating the instruction list directly. (Same root cause as #2's
   *symptom* class: a `HashMap` erases the very information you are checking.)
5. **Unbounded AST recursion.** `call_ast` reset `depth = 0` on every entry, so
   the AST interpreter had no effective depth limit and overflowed the stack on
   infinite recursion. Fixed by splitting the reset-once public entry point from
   the recursive `ast_call`.

## 6. Reference material actually used

The `llvm-project` sparse checkout contains no `llvm/examples/Kaleidoscope`
(the sparse set is `llvm/lib/IR`, `llvm/lib/Analysis`,
`llvm/lib/Transforms/Utils`, `llvm/include/llvm/IR`, `llvm/docs`), so the
Kaleidoscope tutorial was used from published public knowledge, not from a file
in the checkout. Concretely:

* **The Kaleidoscope tutorial** (public, fair reference) influenced: the
  language shape, the "each top-level expression becomes an anonymous function"
  convention, and the `icmp ne x, 0` test for a non-zero condition.
* **`llvm/docs/LangRef`** (public, fair reference) influenced: the *textual
  form* of the emitted IR — `define`, `declare`, `br i1`, `label %x(...)`,
  `call i64 @f(...)`, `icmp slt`, the `%v<n>` naming convention, and the fact
  that a `define` has a parameter list with type prefixes. This is a design
  reference for the printer, not a copy of `llvm/lib/IR/AsmWriter.cpp`.
* **General knowledge of LLVM's IR model** — `Value`/`User` split, the
  "instruction is a value that is also a user" property, block arguments, and
  the iterative dominator algorithm as described in public teaching material —
  informed the data-structure shapes in `src/ir.rs`.

Files in the checkout that were **not** read for code (they are the large `.cpp`
implementations, and copying from them is precisely what this exercise
forbids): `llvm/lib/IR/*.cpp`, `llvm/lib/Analysis/*.cpp`,
`llvm/lib/Transforms/Utils/*.cpp`.

No LLVM source was copied, adapted, or transliterated. The file
`DESIGN-NOTES.md` is this audit trail.

## 7. Honesty about interpreter depth

`Limits::default().max_depth` is 256, and that number was **measured**, not
guessed. `cargo test` runs each test on a thread with a ~2 MiB stack; a debug
build of the IR interpreter overflowed that stack somewhere between 505 and 512
frames, and the AST interpreter overflowed even earlier (it allocates a scope
map per call). 256 gives roughly a 2x margin. The measurement is recorded by
`tests/depth_and_budget.rs`, and the deep-limit path is exercised on a thread
with an explicit 64 MiB stack. If the interpreter gets bigger frames, that test
starts crashing rather than returning an error — which is the intended signal.

## 8. Deliberate omissions, and why

* **No `alloca`/`load`/`store`, no mem2reg.** The language has no assignment, so
  they would be dead weight. (`tests/codegen_ir.rs::var_introduces_no_memory_operations`
  asserts the opcode set contains nothing memory-related — and fails to compile
  if a memory opcode is ever added to `Kind`.)
* **No reassociation.** `1 + x*2 + y` is not rewritten. An associative
  simplifier needs a canonical ordering over operands and a genuinely different
  equality notion than "the same `Value`", which would double the size of the
  pass for a language with no loops worth unrolling.
* **No phi-less insertion of unreachable-block cleanup.** DCE removes
  *instructions*; it does not remove blocks. An unreachable block is reported by
  the verifier (it conservatively fails the dominance check for uses inside it)
  but is left in the IR. Fine for a toy; would be a bug in a real compiler.
* **No code generation, no bitcode, no JIT.** Explicitly out of scope for this
  task; code generation belongs to the Cranelift task. Keeping the scope honest
  is why the emitter says "no compatibility claim" in its own module docs.
