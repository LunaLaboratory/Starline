# SPEC.md — cranemin design

This is the design document for `rewrite/`: what the IR looks like, what the
machine-level contract is, and exactly what each pass guarantees. Where a
number matters (frame layout, register pool) it is written down so the emitted
assembly can be checked by hand.

The pipeline is:

```
toy source ─▶ lexer ─▶ parser ─▶ ast ─▶ ssa::build ─▶ ir::Function
ir ─▶ isel::select ─▶ isel::VInst ─▶ regalloc::allocate ─▶ regalloc::MInst
MInst ─▶ peephole::optimize ─▶ MInst ─▶ emit::emit_program ─▶ .s (AT&T)
```

IR text (`.clif`) may be used as input directly, in which case only the last
three stages run.

---

## 1. The IR (`src/ir.rs`)

A function is a list of blocks in a single total order; there is no separate
control-flow graph object and no block-id renumbering pass.

```text
function $fib(v0: i64) {
block0(v0: i64):
    v1 = iconst 2;
    v2 = icmp lt v0, v1;
    brif v2 block1() block2();

block1():
    return v0;

block2():
    jump block3();

block3():
    v3 = iconst 1;
    v4 = isub v0, v3;
    v5 = call $fib(v4);
    ...
    return v9;
}
```

* `ValueId` is `u32`; `num_values` is the exclusive upper bound.
* **Block parameters, never PHI nodes.** A `brif`/`jump` successor receives its
  values as block parameters, so every value still has exactly one definition.
  The IR form is therefore *not* the classic "PHI at the top of a block" form
  but the "arguments on the edges" form.
* Every block ends in exactly one terminator: `jump`, `brif` or `return`.
  `Function::finish` appends `return 0` to any block that does not, and the
  only blocks that can need it are unreachable merge blocks.
* Instructions are a flat struct (`opcode`, `result`, `args`, `imm`, `cond`,
  `callee`, `blocks`) rather than an enum per opcode. This keeps
  `Display`/`parse` trivially symmetric.
* Opcodes: `iconst iadd isub imul idiv irem ineg icmp band bor bnot load store
  call jump brif return`. One type only, `i64`; `icmp` produces `0`/`1`.
* Text form: `Display` and `parse_function`/`parse_program` are exact inverses.
  Value names are `v<n>` (`u32`), block names are `block<n>`, callees are
  `$name`. Comments (`#`, `//`, `/* */`) are allowed anywhere.

### Semantic choices fixed by this spec

* `&&` / `||` are **evaluated without short-circuiting**; each side is
  normalised to `0`/`1` with `icmp ne x, 0` and combined with `band` / `bor`.
* `!x` is `icmp eq x, 0` (a comparison, not a bitwise op).
* `-x` is `ineg`.
* Division and remainder are signed (`idivq`), i.e. C-style truncation.
* A `let` inside a branch introduces a binding whose lifetime ends with the
  branch; only names bound *before* the join and assigned inside it (and not
  shadowed by such a `let`) get a merge parameter.

---

## 2. AST → SSA (`src/ssa.rs`)

`build` walks the AST keeping a stack of lexical scopes
(`Vec<Vec<(String, ValueId)>>`); lookup searches the innermost scope first and,
inside a scope, the most recent binding wins.

* **`let` / assignment** push a new binding (`name → value`).
* **`if`**: create `then`, `else`, `merge`; compute the join set
  (`assigned_names(then ∪ else) ∩ currently-bound − let-shadowed`); run each
  branch on a **clone** of the scope stack, then read the joined values off the
  clone; restore the original stack and bind the join names to the merge
  block's parameters. Cloning is what lets a branch's assignments be visible
  to the join while branch-local `let`s disappear.
* **`while`**: create `header`, `body`, `after`. The header and the exit block
  get **their own** value ids (a block parameter is a definition, so two blocks
  cannot share one value). Structure:
  `entry → header → (body → header)* → after`.
* A `return` inside a branch terminates that branch, and the join edge is then
  simply not emitted (`emit_flow`), which is why no dead control flow appears
  after a `return`.
* Unreachable blocks may still exist (e.g. both arms `return`); they get a
  `return 0` and are never executed.

`Function::validate()` checks the invariants every later pass relies on: one
definition per value, terminator per block, and argument counts matching the
target's parameter count. `compile_source` runs it on every function.

---

## 3. Virtual instructions (`src/isel.rs`)

Two address types:

* `Reg = V(u32) | P(PReg)` — virtual or physical.
* `Operand = Reg | Imm(i64)`.

`VInst` is the instruction **before** allocation and is two-address in the x86
tradition (`dst op= src`), so a binary op becomes two instructions:

```
v3 = iadd v1, v2        becomes
mov v1 -> v3            (VInst::Mov)
add v2 -> v3            (VInst::Alu { op: Add })
```

This keeps the instruction set small and makes the allocator's job a plain
interval problem; the cost is extra moves, which the peephole does not remove
(no copy propagation).

`isel::select` is a single `match` over the IR opcode. It also does the work a
real backend would put in separate phases:

| IR | selection |
|----|-----------|
| `iconst` | `Mov { imm }` |
| `iadd/isub/imul/band/bor` | `Mov` + `Alu` |
| `ineg` | `Mov` + `Neg` |
| `icmp c, a, b` | `Mov a -> r`, `Cmp r, b`, `Setcc r, c` |
| `bnot a` | `Mov a -> r`, `Cmp r, $0`, `Setcc r, eq` |
| `idiv/irem` | `DivSetup a` (`%rax = a`), `Cqo`, `Idiv b`, then `Quo`/`Rem` |
| `load i` | `LoadIdx r, i, cmem` → `movq cmem(,%r,8), %dst` |
| `store i, v` | `StoreIdx i, v, cmem` |
| `call f(args)` | `Call { name, args, dst }` — the ABI moves are inserted by the allocator |
| `jump t(args)` | one `Mov` per block parameter, then `Jmp` |
| `brif c, t(a), f(b)` | `Cmp c, $0`, arg moves, `Jcc ne t`, arg moves, `Jmp f` |
| `return v` | `Mov %rax, v`, `Ret` |

The explicit `Cmp c, $0` before a conditional branch is what makes `brif`
correct on any value: the condition is a *value*, not flags.

Labels are `.L<function>_b<block>` (the leading dot keeps them local to the
assembler).

---

## 4. ABI and frame layout

System V AMD64:

* arguments in `%rdi %rsi %rdx %rcx %r8 %r9` (at most six);
* return value in `%rax`;
* `%rbp` is the frame pointer, always;
* integer scratch: `%rax` for `idiv` results/division itself, `%rdx` for the
  remainder.

The allocator pool is **callee-saved only** — `%rbx %r12 %r13 %r14 %r15` —
because a value parked in one of those survives a `call` for free. `%r10` and
`%r11` are scratch and are only ever live inside the resolution of a single
instruction, so being caller-saved does not matter.

Emitted prologue (for a function using `%rbx %r13 %r14 %r15` and two spill
slots):

```asm
fib:
    pushq %rbx          # callee-saved registers, lowest first
    pushq %r13
    pushq %r14
    pushq %r15
    pushq %rbp
    movq  %rsp, %rbp
    subq  $16, %rsp     # spill area, rounded up to 16
```

The callee-saved registers sit **above** `%rbp` and the spill slots **below**
it (`-8*(k+1)(%rbp)`), so the two areas never overlap; `movq %rbp, %rsp` in the
epilogue discards the frame in one instruction. `Ret` is compiled to
`jmp .Lepi_<function>`, and the epilogue then does
`movq %rbp,%rsp; popq %rbp; popq …; ret`.

Alignment: at function entry `%rsp ≡ 8 (mod 16)`. After `1 + used.len()`
pushes it is `8 - 8*(n+1)`; that is `0 (mod 16)` exactly when the number of
saved callee-saved registers is **even**, so the prologue adds a
`subq $8, %rsp` pad when it is odd, and the `subq $frame` is always a multiple
of 16. `%rsp` is therefore 16-byte aligned at every `call`.

`load`/`store` address `cmem`, a 65536-byte `.bss` array, as
`movq cmem(,%rIndex,8), %dst` / `movq %val, cmem(,%rIndex,8)`; the object is
only emitted when some function references it.

---

## 5. Register allocation (`src/regalloc.rs`)

Linear scan over the instruction sequence of one function.

1. **Intervals.** For each virtual register, `first` and `last` are the indices
   of its first and last touch (definition or use). A value live across a loop
   back edge gets an interval that spans the whole loop, because the back edge
   is simply a later instruction in the emitted sequence — no separate loop
   analysis is needed.
2. **Scan.** Intervals are visited in start order. Active intervals whose end
   is before the current start are retired and their registers freed. A value
   takes the lowest-numbered free pool register (deterministic, and it lets a
   value reuse the register of one that just died). If no register is free, the
   active interval that ends **last** is spilled; if it ends after the current
   one, its register is reused, otherwise the current value is spilled.
3. **Spilling.** One 8-byte slot per spilled value, held for its whole life:
   stored after its definition, reloaded before every use. `n_slots` slots are
   reserved and `frame = ceil(n_slots * 8 / 16) * 16`.

Resolution of one `VInst` into `MInst`s:

* spilled *use* → `SpillLoad r10|r11, slot` prefix;
* *register* use that must be a register (`Cmp` left side, `idiv` divisor,
  memory index) → an immediate is materialised into a scratch first;
* spilled read-modify-write definition → `SpillLoad` prefix and `SpillStore`
  suffix;
* spilled pure definition → `SpillStore` suffix;
* `Call` arguments are moved straight into the argument registers (a spilled
  argument is `SpillLoad`-ed directly into `%rdi`, `%rsi`, …), and the result is
  moved out of `%rax` (or stored, if the call's destination is spilled).

Scratches `%r10`/`%r11` are allocated per instruction, at most two at a time —
which is why every instruction here has at most two spilled operands.

`Allocated` reports `code`, `n_slots`, `used_regs` (the callee-saved registers
the prologue must save) and `spills`.

---

## 6. Peephole (`src/peephole.rs`)

Post-allocation, adjacency-only rewrites, applied to a fixed point:

| # | pattern | action |
|---|---------|--------|
| 1 | `mov %rax, %rax` | delete |
| 2 | `add $0, %r` / `sub $0, %r` / `imul $1, %r` | delete |
| 3 | `mov %r,N(%rbp)` then `mov N(%rbp),%r` | delete the **reload** |
| 4 | `mov N(%rbp),%r` then `mov %r,N(%rbp)` | delete the **store** |
| 5 | `jmp .Lx` then `.Lx:` | delete the jump |

The pass walks the stream **backwards** and keeps the already-emitted
successor at hand, so every rule can inspect the pair `<candidate, successor>`
even at the very end of the stream (a forward pass cannot, which is why a
trailing no-op would otherwise survive).

Safety notes per rule: rules 1 and 2 remove instructions with no observable
effect. Rules 3 and 4 require the *same* register and the *same* slot to be
involved and nothing in between, so the remaining instruction produces exactly
the state the pair would have produced. Rule 5 is a fall-through.

Not implemented: copy propagation, redundant load elimination across other
instructions, branch inversion, dead code elimination.

---

## 7. Emitter (`src/emit.rs`)

Plain text generation, no object-file writer:

```asm
    .text
    .globl fib
    .type fib, @function
fib:
    …
    .size fib, .-fib
    .bss            # only if load/store was emitted
    .align 8
cmem:
    .zero 65536
```

`emit::start_stub("main")` appends a `_start` that calls `main`, exits with its
return value (`movq $60, %rax; syscall`) and starts with `.text` so it can
safely follow the `.bss` block. The kernel keeps only the low 8 bits of the
exit status, which is why every E2E expectation below is below 256.

`MInst` spellings: `movq/addq/subq/imulq/andq/orq`, `cmpq`, `set<cc>` +
`movzbl` (the 32-bit write zero-extends, which is what makes a `setcc` result a
clean `i64`), `leaq sym(%rip)`, `negq`, `movq %rax,…` / `movq %rdx,…`,
`cqto`/`idivq`, `call name`, `jmp`/`j<cc>`, and `movq …(,%r,8)` for `cmem`.

---

## 8. Testing strategy

| level | file | guarantee |
|-------|------|-----------|
| unit | `tests/regalloc.rs` | pool contents, exact spill counts for 6/7/8 live values, register reuse, covers `use-before-def`, `MInst::is_physical()` on everything |
| unit | `tests/peephole.rs` | each rule fires, non-matching pairs do not, composition to a fixed point |
| integration | `tests/ssa.rs` | `Function::validate()` holds for every program shape; join parameters appear exactly where the spec says they must |
| integration | `tests/ir_roundtrip.rs` | text form is a true inverse; malformed input is rejected with a message |
| end-to-end | `tests/e2e.rs` | `as` + `ld` + run + exit status: `fib(10)=55`, `1..10=55`, if/else=42, memory=42, div/rem=143, `&&`/`||`=7, nested loops=30, eight live values (spill path)=36 |

The spill case is deliberately a *semantic* test: eight simultaneously live
values force the pool of five to spill, and the program still has to produce
36, which only happens if the spill/reload pairs are placed correctly.

---

## 9. Known limitations

* `&&`/`||` are not short-circuiting;
* no constant folding, so `2 + 3` still emits two moves and an add;
* no copy propagation, so the two-address form produces redundant `mov`s;
* the whole function is emitted with `%rbp` as a frame pointer and the spill
  area is always below it;
* `cmem` is a single 64 KiB object with no bounds checking;
* at most six parameters; more are rejected by instruction selection;
* no floats, no SIMD, no tail calls, no multi-target, no JIT.
