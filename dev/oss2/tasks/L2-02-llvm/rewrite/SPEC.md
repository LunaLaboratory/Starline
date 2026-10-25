# SPEC — the `kal` language and the llvmmini IR

This document is the normative description of what `llvmmini` accepts and what
its IR means. Anything not stated here is not guaranteed.

## 1. The `kal` language

`kal` is the Kaleidoscope tutorial language with `<` as its only comparison, an
integer-only type system (`i64`), and a `var` construct.

### 1.1 Lexical structure

* Whitespace and newlines are insignificant except for line counting.
* Comments run from `#` to the end of the line.
* Identifiers start with `[A-Za-z_]` and continue with `[A-Za-z0-9_]`.
* Number literals are decimal digit sequences and must fit in an `i64`.
  Anything else is an error.
* The only accepted non-alphanumeric bytes are `+ - * / < = ( ) , ;`. Every
  other byte — including non-ASCII — is an error. In particular there is no
  `%`, `!`, `&`, `|`, `{`, `}`, `[`, `]`, `.`, or `"`.
* Reserved words, usable as keywords only: `def extern if then else for in var`.

### 1.2 Grammar

```
program   := top*

top       := 'def' prototype expr [ ';' ]
           | 'extern' prototype [ ';' ]
           | expr ';'

prototype := ident '(' [ ident { ',' ident } ] ')'

expr      := primary { binop primary }
binop     := '+' | '-' | '*' | '/' | '<'        -- < is loosest, then +/-, then */div

primary   := number
           | ident [ '(' [ expr { ',' expr } ] ')' ]
           | '(' expr ')'
           | 'if' expr 'then' expr 'else' expr
           | 'for' ident '=' expr ',' expr [ ',' expr ] 'in' expr
           | 'var' binding { ',' binding } 'in' expr
binding   := ident '=' expr
```

Notes:

* Binary operators are **left associative**. `1 - 2 - 3` is `(1-2)-3`.
* Precedence, loosest first: `<`, then `+`/`-`, then `*`/`/`. Parentheses
  override.
* A `for` header is not greedy: in `for i = 0, n, 3 in i * i`, the `, 3`
  belongs to the header, not to `i * i`.
* A `;` is **required** after a top-level expression and **optional** after
  `def` and `extern`.
* A reserved word cannot be used as a variable, parameter, or function name.

### 1.3 Types and values

The only type is `i64`. There are no floats, pointers, arrays, strings, or
booleans as a separate type.

* All arithmetic is **wrapping** (`i64::wrapping_add` and friends), so
  `9223372036854775807 + 1` is `i64::MIN`.
* Division and remainder **trap** on a zero divisor. This is a runtime error,
  never a silent zero or an undefined value, and constant folding deliberately
  refuses to fold it.
* A condition is **true when non-zero**, matching the `icmp ne x, 0` the code
  generator emits for `if`.

### 1.4 Semantics of expressions

`Expr::Number(n)` evaluates to `n`.

`Expr::Variable(name)` looks the name up in the lexical environment. The
innermost binding wins; a `var` or `for` variable shadows an outer one only
inside its body. Referring to an unbound name is a compile-time error.

`Expr::Binary(op, l, r)` evaluates `l` then `r` (left to right). `/` is integer
division. `<` yields `1` or `0`.

`Expr::Call(name, args)` resolves `name` among the prototypes collected from the
*whole* program before any body is lowered, so a definition may call a function
declared after it. Argument count is checked at each call site. Functions are
**not values**: they may only be named, never passed or returned, which is why
`f(g(x))` is a compile error rather than an application.

`Expr::If(c, t, e)` evaluates `c`. If it is non-zero the result is `t`,
otherwise `e`. `then`/`else` are both evaluated eagerly at code-generation time
but only one runs at interpretation time.

`Expr::For { var, start, end, step, body }`:

1. `start`, `end` and `step` (default `1`) are evaluated **once**, in the block
   enclosing the loop.
2. The loop variable takes the values `start`, `start + step`, ... and the body
   runs for each value strictly less than `end`.
3. If `start >= end` the body does not run and the result is `0`.
4. The result of the whole expression is the **last** body evaluation, or `0` if
   the body never ran.
5. A `step` of `0` never terminates. The interpreters impose a step budget and
   report `StepBudgetExceeded` rather than hanging.

`Expr::Var { vars, body }` introduces single-assignment bindings visible in the
body and in each later initialiser. There is no assignment to an existing
binding, so the entire construct compiles to SSA values without any memory.

### 1.5 Top-level items

* `def` lowers to a `Function` with the given parameters and one body.
* `extern` declares a function with no body. It may be called from code, but
  calling it at run time is an error (`NoBody`), because the interpreter has no
  implementation to run.
* A bare top-level expression lowers to a zero-argument function named
  `__anon_expr_<index>`, where `<index>` is its position among the top-level
  items. The value the CLI reports is the **last** such expression.

## 2. The IR

### 2.1 Overview

The IR is a module of functions; a function is a list of basic blocks; a block
is a label, a list of block arguments, and a straight-line list of instructions
ending in exactly one terminator.

The single type is `i64`, so types are not modelled in the data structures; the
emitter prints `i64` everywhere.

### 2.2 Values

```
Value ::= Constant(i64)        -- a literal
        | Argument(u32)        -- the i-th parameter of the enclosing function
        | BlockArg(u32)        -- a basic-block argument
        | InstResult(u32)      -- the value an instruction defines
```

Numeric ids for `Argument`, `BlockArg` and `InstResult` all come from one
per-function counter starting at the parameter count, so every named value in a
function is unique.

An `Inst` is simultaneously a value (it may define a result id) and a user (it
references other values as operands). That flattens the llvm::Value / llvm::User
split into one struct.

### 2.3 Instructions

```
Add (l r)        l + r   (wrapping)                 defines a value
Sub (l r)        l - r   (wrapping)                 defines a value
Mul (l r)        l * r   (wrapping)                 defines a value
SDiv (l r)       l / r   (traps on r = 0)           defines a value
SRem (l r)       l % r   (traps on r = 0)           defines a value
ICmp (p l r)     signed compare, yields 0 or 1      defines a value
Call (f args)    call function f                    defines a value
Br (dest args)   jump to dest, pass args
CondBr (c t ta f fa)
                 if c != 0 jump to t else to f      -- never defines a value
Ret (v)                                               -- never defines a value
```

`SRem(`/`SDiv`) are modelled even though `kal` has no `%` operator, because the
optimiser and the interpreter are uniformly defined over them.

`Pred` is one of `slt sgt sle sge eq ne`. The front end only ever emits `slt`
(for `<`) and `ne` (to test "is non-zero").

### 2.4 Block arguments instead of PHI

There is no `phi` opcode. A merge passes its incoming value along the branch:

```text
entry:
  %v1 = icmp slt i64 %v0, 2
  br i1 %v1, label %then, label %else

then:
  br label %ifcont(i64 %v0)

else:
  %v4 = sub i64 %v0, 1
  %v5 = call i64 @fib(i64 %v4)
  br label %ifcont(i64 %v5)

ifcont(%v3):
  ret i64 %v3
```

`ifcont` takes one block argument; each incoming `br` supplies one value; the
argument binds on arrival at the block. This is the semantics the interpreters
implement, and the semantics the verifier's dominance checks are written against.

A `for` lowers the same way, with the induction variable as a block argument of
the loop header and the result as a block argument of the exit block. The
zero-iteration case jumps directly from the entry test to the exit block with
the constant `0`.

### 2.5 Consequences for the compiler

Because bindings are single assignment, code generation never emits `alloca`,
`load`, or `store`, and there is no mem2reg pass: the builder maps each source
variable to the `Value` it computed, in a scope stack.

The cost is that a body that ends in a different block from the one it began in
(a nested `for` or `if` inside a loop body) makes the enclosing loop emit its
back-edge into that final block.

## 3. Verifier (subset)

`verify_module` accepts IR that passes **all** of the following, and reports a
human-readable message per violation.

Module level:

* no duplicate function names.

Per function with a body:

* at least one block, and the entry block (index 0) takes no arguments;
* block labels are unique;
* every block ends in exactly one terminator, with no instruction after it;
* a terminator never defines a value;
* every `br`/`condbr` target is a valid block index, and the number of values
  passed equals the number of arguments the target takes;
* every `call` target is a valid function index with matching arity;
* every value id is defined at most once and is below `next_value`;
* every operand is defined — a parameter id in range, a block argument declared
  by some block, or an instruction result — **and** the definition dominates the
  use. For a use in the same block, the defining instruction must precede the
  use.

Dominance is computed by the standard iterative intersection algorithm, with
non-entry blocks initialised from the universal set. Unreachable blocks are
treated conservatively.

Deliberately **not** checked: type consistency (there is only `i64`), memory
SSA, convergence, and anything else from the taller stack.

## 4. Optimisation passes

Three passes, run in the order below and repeated until none reports a change,
with an explicit iteration cap (so a non-monotonic future pass cannot make the
manager loop forever).

### 4.1 `constfold`

Folds `add sub mul sdiv srem icmp` when **both** operands are literals, using
wrapping arithmetic and trapping-free folding (division by zero is left alone).
Folding never applies to an identity form even when one side is constant; that
is `simplify`'s job.

Folding is a single sweep. `1 + 2 * 3 - 4` needs three sweeps, which is exactly
why the manager iterates.

### 4.2 `simplify`

| pattern | becomes |
|---|---|
| `x + 0`, `0 + x` | `x` |
| `x - 0` | `x` |
| `x - x` | `0` |
| `x * 1`, `1 * x` | `x` |
| `x * 0`, `0 * x` | `0` |
| `x / 1` | `x` |
| `x rem 1` | `0` |
| `x < x`, `x > x`, `x = x`, `x != x` | `0` |
| `icmp ne (icmp P a b), 0` | `icmp P a b` |

Rewrites that drop a use (`x * 0`) are safe because DCE never removes a `Call`,
so evaluating `x` still happens.

Rewrites may chain, and the substitution table is resolved to its end before
being applied, so the result is independent of `HashMap` iteration order.
Applying chained rewrites in arbitrary order can otherwise reintroduce a
reference to a deleted value.

### 4.3 `dce`

Removes instructions whose result is never referenced and which are pure.
Terminators (`br`, `condbr`, `ret`) and `call` are never removed.

DCE is a single sweep, so a chain of dead instructions is removed over several
iterations.

## 5. Interpreter semantics

Two tree walkers, one over the AST and one over the IR.

The AST interpreter holds a lexical scope of `String -> i64` bindings, saving and
restoring shadowed names around `var` and `for` bodies.

The IR interpreter holds **one** `HashMap<value id, i64>` frame per function
call. Block arguments are bound on arrival from the branch's argument list. The
frame is not cleared between blocks, which is correct precisely because the
verifier guarantees every value referenced dominates its use.

Common rules for both:

* arithmetic is `i64::wrapping_*`;
* division and remainder by zero produce `RunError::DivByZero`;
* `Limits::max_depth` counts nested calls (default `256`, measured for a 2 MiB
  test thread) and produces `CallDepthExceeded`;
* `Limits::max_steps` counts interpreted instructions/expressions (default
  `20_000_000`) and produces `StepBudgetExceeded`;
* the error vocabulary is identical on both levels, so a disagreement is a
  *value* mismatch rather than an excuse to make the errors differ.

## 6. Text emission

The printer produces LLVM-IR-**style** text. It is not LLVM IR and must not be
fed to `llvm-as`.

| llvmmini | real LLVM |
|---|---|
| only `i64` | full type system |
| `%v0`, `%v1`, ... for every named value | `%0`, `%1`, ... for unnamed values |
| `br label %m(i64 %v0)` | `br label %m(%v0)` (block-arg proposal syntax) |
| `ifcont(%v3):` for a block with arguments | no production equivalent |
| `__anon_expr_0` for a top-level expression | `@0` |
| no attributes, no linkage, no metadata | all of them |

Example:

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

ifcont(%v3):
  ret i64 %v3
}

declare i64 @sin(i64 %v0);
```

## 7. Explicitly out of scope

* Code generation (target: `projects/software/oss2/tasks/L2-04-cranelift`).
* Bitcode reading/writing, and JIT.
* First-class / higher-order functions.
* Any memory model, mutation, or `alloca`/`load`/`store`.
* Loops that terminate for a non-positive step; the step budget converts a
  step-zero loop into `StepBudgetExceeded`.
* Floats, booleans as a type, strings, arrays, structs.
* LLVM IR compatibility in either direction.
