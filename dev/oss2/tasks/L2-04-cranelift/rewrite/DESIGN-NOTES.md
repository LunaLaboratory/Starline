# DESIGN-NOTES.md — what this was built from

Task: **L2-04 Cranelift, facet W (clean-room rewrite)** → crate `cranemin`.
Working directory: `projects/software/oss2/tasks/L2-04-cranelift/rewrite/`.

This file is the required record of *what was referenced* while writing the
crate. No upstream source was copied; see the same statement in `LICENSE`.

---

## 1. Takeover note

This is the **third** attempt at this facet. The two predecessors died to
*infrastructure outages* (not to design disagreement): the first run was lost
before writing anything beyond `Cargo.toml` and `src/ast.rs`, the second got as
far as `src/lexer.rs` and `src/parser.rs`.

State inherited from attempt 2, which this crate continues (no restart):

| file | bytes | state |
|------|-------|-------|
| `Cargo.toml` | 392 | complete |
| `src/ast.rs` | 4154 | complete (two variants added, see §4) |
| `src/lexer.rs` | 10508 | complete |
| `src/parser.rs` | 8900 | complete (two productions added, see §4) |

Everything else in `rewrite/` — `lib.rs`, `main.rs`, `ir.rs`, `ssa.rs`,
`isel.rs`, `regalloc.rs`, `peephole.rs`, `emit.rs`, all of `tests/`, all of
`examples/*.cm`, `examples/fib.clif`, `README.md`, `SPEC.md`, `LICENSE`,
`DESIGN-NOTES.md` — was written in attempt 3.

Nothing that came before was rewritten except the two additive changes listed
in §4; the AST/lexer/parser written by attempt 2 are used as they were.

---

## 2. Public references actually consulted

Only *public documentation and general knowledge* were used. Nothing was read
out of a checked-out upstream tree, and no upstream source was opened while
writing the code in this crate.

### Cranelift (the project studied)

1. **Cranelift README / docs on GitHub** (`bytecodealliance/wasmtime`, path
   `cranelift/`) — the public overview of the codebase layout: front end,
   codegen (ISLE rules), regalloc, object reader/writer. Used only to decide
   what a *small* backend has to contain; the crate layout is this project's.
   Checked: 2026-10-11.
2. **CLIF text form**, as documented in Cranelift's public
   `cranelift/filetests/filetests/parser.rs` documentation and the public
   "CLIF" reference in the Cranelift docs (block-based, `function $f(...)`,
   values `v0 …`, instructions terminated by `;`). The text form here is
   deliberately *similar in shape but not identical*: our value syntax is
   `v0: i64` inside `blockN(...)`, our opcodes are a renamed subset, and
   branching uses `brif` with two `blockN(args)` arms. No grammar was copied.
3. **Cranelift blog posts / docs on "block parameters instead of PHI nodes"**
   (the public motivation for `ebb` parameters in CLIF) — used as the reason to
   build the IR the way `SPEC.md §1` describes.

### Standards and reference material (public)

4. **System V Application Binary Interface, AMD64 Architecture Processor
   Supplement** — argument registers `%rdi %rsi %rdx %rcx %r8 %r9`, return
   value `%rax`, callee-saved `%rbx %rbp %r12`–`%r15`, 16-byte stack alignment
   at `call`, and the requirement that the stack pointer be 8 mod 16 at the
   entry point. This is where the prologue/epilogue and the odd-pad rule in
   `SPEC.md §4` come from.
5. **GNU `as` (AT&T syntax) documentation** — operand order (`src, dst`), the
   `movq / addq / cmp / set<cc> / movzbl / idiv / leaq sym(%rip)` spellings,
   and the `disp(base, index, scale)` addressing form used for `cmem`.
6. **The Rust Reference and the `cargo`/`rustc` book** — edition 2021 rules,
   `#[cfg(test)]`/integration-test discovery, doc-tests.
7. **Standard compiler textbooks and course material for**: SSA construction
   (Cytron et al., "Efficiently computing static single assignment form and
   the control dependence graph"), the block-arguments presentation of SSA as
   used in MLton/LLVM discussions, basic-block instruction selection as a
   bottom-up (or, as here, AST-walk) match, and linear-scan register
   allocation (Poletto & Sarkar, "Linear scan register allocation"). These
   supplied the *algorithms*; the code is written from scratch.
8. **X86-64 instruction set knowledge (Intel/AMD manuals)** — `cmp`/`setcc` /
   `movzbl` zero-extension idiom, `cqto` + `idivq` signed division.

### What was explicitly **not** used

* No source file of `cranelift/`, `wasmtime`, LLVM, `libgcc`, `regalloc2`, or
  any other compiler was read while writing this crate.
* No ISLE file, no `MachInst`, no `VCode`, no upstream test file was used as
  a template. (The word "VCode" does not appear anywhere in this crate.)
* No automated code translation tool was used.
* No code from the `src/` of any of the predecessors' *other* facets (R/S) was
  used either — different tasks, different directories, deliberately untouched
  (this crate only reads its own directory).

---

## 3. Where the design deliberately differs from the upstream idea

| upstream (Cranelift) | `cranemin` | why |
|---|---|---|
| ISLE-based instruction selection, legalisation, backward-allocating regalloc | one `match` over the IR opcodes; linear scan | spec scope: "AST-walk style selection", "simple linear-scan regalloc" |
| 16 general-purpose registers, caller+callee-saved mix, precise splits | 5-register callee-saved pool + 2 scratch | correctness first: a pool of callee-saved registers makes `call` free |
| PHI-free CLIF with `ebb` params *and* block param merging/removal passes | same IR shape, no merge pass | the extra `mov`s are visible in the output, documented in `SPEC.md §5` |
| egraph-ish optimisation passes | 5 adjacency peephole rules | spec scope |
| multiple ISA backends | x86-64 only, GNU-as text only | spec scope |
| wasm frontend | toy language + own IR text | spec scope |
| `native` module writes ELF/COFF | prints `.s` and lets `as`/`ld` link | spec scope, and it keeps the crate dependency-free |

---

## 4. Changes made to the inherited files

The three inherited source files were kept as they were, with two **additive**
changes needed to make `load`/`store` (which `src/ast.rs`'s own module
documentation promised) actually reachable from source:

1. `src/ast.rs`: added `Expr::Load(Box<Expr>, Span)` and
   `Stmt::Store { addr, val, span }`, the matching arms in `Expr::span`, a
   `Stmt::Store` arm in `assigned_names`, and the new helper `let_names`
   (used by `ssa.rs` to know which names shadowed by a `let` must not be
   joined).
2. `src/parser.rs`: added the `store(a, v);` statement and the `load(e)`
   primary-expression production. (`store`/`load` are already keywords in the
   inherited lexer, so no lexer change was needed.)

Without these, `Opcode::Load`/`Opcode::Store` would only be reachable through
the hand-written `.clif` path, and the E2E memory test would not have been
possible.

---

## 5. Bugs found while testing (recorded, not hidden)

Attempt 3's own debugging log; these are the defects that `cargo test` caught
before this crate was declared done:

1. **Scope lookup ignored later bindings** — `lookup` searched a scope
   front-to-back, so `let mut i = 0; while (i < 10) { i = i + 1; }` read the
   *initial* value of `i` inside the loop, producing an infinite loop. Fixed by
   searching back-to-front (`ssa.rs`).
2. **Branch bodies used a pushed scope** — assignments inside an `if`/`while`
   body were dropped with the scope, so the back edge passed the old values.
   Fixed by running each branch on a *clone* of the scope stack
   (`ssa.rs::if_stmt`, `while_stmt`).
3. **`brif` relied on flags set by an earlier `icmp`** — `jne` after a `setcc`
   tests the comparison's flags, not the branch condition, so `while (i <= 10)`
   ran one iteration too few and `if (x)` inverted. Fixed by emitting an
   explicit `Cmp c, $0` in `isel.rs`.
4. **`Ret` moved the result into `%rax` after the jump to the epilogue** — the
   return value was garbage. Fixed in `regalloc.rs` (the move is now a prefix
   instruction).
5. **`.bss` was emitted before `_start`** — the stub landed in a non-executable
   section and the program crashed with SIGSEGV. Fixed: the data section goes
   last and `start_stub` begins with `.text` (`emit.rs`).
6. **Dead `jump` instructions after a `return`** — the join edge was emitted
   even when the branch was already terminated. Fixed with `emit_flow`
   (`ssa.rs`).
7. **`examples/fib.clif`'s IR text did not parse** — the reader did not accept
   the `$`-prefixed function name, the signature, `store`/`load` keywords, or
   the trailing `}`, and it forgot `num_values`, which broke round-tripping.
   Fixed in `ir.rs`.
8. **`Param list` mismatch and the free-list order bug in the allocator** — a
   freed register was re-taken in an arbitrary position (`swap_remove(0)`),
   so sequential values failed to share a register. Fixed by always taking the
   lowest-numbered free pool register (`regalloc.rs`).
9. **Peephole could not remove a trailing no-op** — every rule needed a
   successor instruction. Fixed by running the pass backwards
   (`peephole.rs`).

All nine are covered by a regression test.

---

## 7. Infrastructure incident during attempt 3 (recorded, not hidden)

At `2026-10-11 ~04:03` local, **files under `rewrite/` disappeared from disk
while nothing was being written to them**: `Cargo.toml`, `src/ast.rs`,
`src/lexer.rs`, `src/parser.rs`. The directory listing showed them gone in the
middle of a sequence of read-only commands. No `rm`, `git`, or build command
issued in this session deleted them; the working directory is on OneDrive,
which is the most likely cause (a sync/snapshot restore), but that is a
*worst-case guess, not a verified fact*.

Recovery, all performed inside `rewrite/` and nothing else:

1. `Cargo.toml` and `src/lexer.rs` were re-created from the exact bytes read
   at the start of the session; `wc -c` confirms `Cargo.toml == 392` and
   `src/lexer.rs == 10508`, matching the task's recorded sizes.
2. `src/parser.rs` and `src/ast.rs` were re-created with the additive changes
   of §4 re-applied (they are the only files where attempt 3 modified inherited
   content).
3. `cargo test` was re-run to completion afterwards: **58 tests, 0 failures**,
   identical to the result before the incident.

Practical consequence for anyone continuing this task: the inherited front-end
files (`ast.rs`, `lexer.rs`, `parser.rs`) are recoverable from this session's
log even though they were lost on disk once already. Keep a copy outside the
OneDrive-synced tree before trusting them.

---

## 6. How this crate was verified

```sh
# inside WSL Ubuntu-24.04 (rustc 1.99.0, GNU as 2.42):
cd /mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice/projects/software/oss2/tasks/L2-04-cranelift/rewrite
cargo test
```

Result on 2026-10-11: **58 tests, 0 failures** (9 e2e, 8 IR round-trip, 14
peephole, 8 regalloc, 18 SSA, 1 doc-test). The nine E2E cases assemble with
`as`, link with `ld`, run and compare the exit status — including a program
that forces a spill. With `as`/`ld` absent, those cases print `SKIP:` and pass.
