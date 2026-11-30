# strict-language lane (crash31-04)

Base: `crash30/10-strict-eval` (`e3e2a36b`). Worktree:
`E:/starail/worktrees/crash31-04-strict-language-t262`.

## Test262 subsets and baseline

`scripts/test262-language.sh` runs six language subsets with the shared
`test262-common.sh` policy (no runtime-semantics change in the runner):

| subset | dirs | pass | fail | skip |
|--------|------|------:|-----:|-----:|
| strict | directive-prologue, global-code, function-code, identifier-resolution | 241 | 94 | 0 |
| eval | eval-code | 73 | 222 | 52 |
| with | statements/with | 120 | 55 | 6 |
| class | statements/class (strict-mode, early-errors, definition, subclass, element syntax), expressions/class/definition | 331 | 84 | 15 |
| generator | statements/generators, expressions/generators | 364 | 167 | 25 |
| iteration-env | statements/for-in, statements/let, block-scope | 336 | 69 | 4 |
| **total** | | **1465** | **691** | **102** |

Baseline reports: `reports/crash31-04-baseline/`. Keyword classification:
`reports/crash31-04-language-classification.md`.

Post-fix (and timeout-controlled re-run for generator/iteration-env) results:
`reports/crash31-04-after/`, `reports/crash31-04-after-rerun/`. Delta summary:
`reports/crash31-04-summary.md`. Totals: **1465 → 1474 pass (+9)**,
**691 → 682 fail (−9)**, skip unchanged at 102. Fixed tests: strict 4
(`directive-prologue/10.1.1-{5,8,11,14}-s`), eval 3 (`cptn-nrml-empty-for`
direct+indirect, `strict-caller-function-context`), with 2 (`cptn-nrml`,
`cptn-abrupt-empty`). No new failures; the first post-fix run's 9 apparent
generator/iteration-env regressions were 5s timeouts and disappeared on a 20s re-run.

`cargo test -j 1 --test strict_language`: **14 passed / 0 failed**.
Full `--no-fail-fast` could not complete: the build-script-generated test
`object_create_prototypes` fails to link because zig cannot create its temp
directory (`ReadOnlyFileSystem`) — an environment issue unrelated to this lane.

## ES2022 failure classification (baseline)

- 160 strict early errors — reserved names (`public`, `implements`, `let`),
  `eval`/`arguments` bindings and assignments, duplicate strict parameters.
- 31 eval/with completion values — empty `with` body and `for` init leaking a
  completion value into `eval`'s result.
- 17 per-iteration environment failures — lexical `for-in`/`for-of` bindings
  leaking past the loop.
- Remaining failures are dominated by missing builtins (`Function`, `$262`,
  global helpers), `Symbol.unscopables`, and class/generator feature gaps that
  are outside this lane.

## Changes

### `src/compiler.rs`

1. `validate_strict_stmts` / `validate_strict_expr` / `validate_strict_pattern`
   perform AST-level strict early-error checks: strict reserved names
   (`eval`, `arguments`, `implements`, `interface`, `let`, `package`, `private`,
   `protected`, `public`, `static`, `yield`) as bindings or assignment targets,
   and duplicate parameter names in strict functions. Strictness is inherited
   into nested functions and is always on inside class bodies. Called from
   `compile_with_strict` and `compile_function_body`. Source-text-only early
   errors (octal literals/escapes) are not representable in the Bang AST.
2. `Stmt::With` clears the completion value on entry and requires one on exit:
   `eval('1; with({}) {}')` is now `undefined`, abrupt completions keep their
   own value.
3. `Stmt::For` clears the completion value after the init statement, so
   `eval('for(false;false;false);')` is `undefined` rather than `false`.
4. `Stmt::ForIn` / `Stmt::ForOf` emit `ExitBlock` at the end of each iteration
   and patch `continue` through it, so a lexical binding does not shadow the
   outer scope after the loop. Distinct per-iteration bindings are preserved.

### `tests/strict_language.rs`

New integration tests cover each of the four fixes above (strict early errors,
strict inheritance into nested functions/direct eval, `with`/`eval` completion,
and per-iteration environment cleanup).

## Build / test commands

All `cargo` invocations go through the shared flock slot:

```
CARGO_TARGET_DIR=/mnt/e/starail-target-crash31-04-strict-language-t262 \
bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh \
  cargo test -j 1 --test strict_language
```
