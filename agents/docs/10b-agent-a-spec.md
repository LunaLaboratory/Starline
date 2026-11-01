# 10B Agent A: ECMAScript Spec Analysis — Per-Iteration Environment (`CreatePerIterationEnvironment`)

Scope: ECMA-262 (2024/2025/2026 editions) iteration statements, focused on per-iteration lexical environments. Docs only.

## 1. Spec references

- `14.7.1.2` Runtime Semantics: `LoopEvaluation`
- `14.7.4.2` Runtime Semantics: `ForLoopEvaluation`
- `14.7.4.3` `ForBodyEvaluation(test, increment, stmt, perIterationBindings, labelSet)`
- `14.7.4.4` `CreatePerIterationEnvironment(perIterationBindings)`
- `14.7.5.5` Runtime Semantics: `ForInOfLoopEvaluation`
- `14.7.5.6` `ForIn/OfHeadEvaluation(uninitializedBoundNames, expr, iterationKind)`
- `14.7.5.7` `ForIn/OfBodyEvaluation(lhs, stmt, iteratorRecord, iterationKind, lhsKind, labelSet [, iteratorKind])`
- `14.7.5.3` `ForDeclarationBindingInitialization`
- `14.7.5.4` `ForDeclarationBindingInstantiation`

## 2. `for` with lexical declaration (`for (let/const ...; ...; ...)`)

### 2.1 `ForLoopEvaluation` (lexical production)

1. Let `oldEnv` be the running execution context's `LexicalEnvironment`.
2. Let `loopEnv` be `NewDeclarativeEnvironment(oldEnv)`.
3. Let `isConst` be `IsConstantDeclaration` of `LexicalDeclaration`.
4. Let `boundNames` be the `BoundNames` of `LexicalDeclaration`.
5. For each `name` in `boundNames`:
   - if `isConst`: `loopEnv.CreateImmutableBinding(name, true)`
   - else: `loopEnv.CreateMutableBinding(name, false)`
6. Set the running execution context's `LexicalEnvironment` to `loopEnv`.
7. Let `forDecl` be `Completion(Evaluation of LexicalDeclaration)`.
8. If `forDecl` is abrupt:
   - restore `LexicalEnvironment` to `oldEnv`
   - return `? forDecl`
9. If `isConst` is false, let `perIterationLets` be `boundNames`; else let `perIterationLets` be a new empty List.
10. If the first `Expression` is present, let `test` be it; else empty.
11. If the second `Expression` is present, let `increment` be it; else empty.
12. Let `bodyResult` be `Completion(ForBodyEvaluation(test, increment, Statement, perIterationLets, labelSet))`.
13. Restore `LexicalEnvironment` to `oldEnv`.
14. Return `? bodyResult`.

Key points:
- The `loopEnv` is created once and is the environment in which the initializer (`let x = 0`) is evaluated.
- `perIterationLets` contains the bound names only for `let` (mutable) declarations. For `const`, it is empty, so no per-iteration environment is created by `CreatePerIterationEnvironment`.
- `var` loops use a different production and do not create `loopEnv` or per-iteration environments; the `var` binding lives in the function/global environment and is shared.

### 2.2 `ForBodyEvaluation`

1. Let `iterationResult` be `undefined`.
2. Perform `? CreatePerIterationEnvironment(perIterationBindings)`.
3. Repeat:
   1. If `test` is not empty:
      1. Let `testRef` be `? Evaluation of test`.
      2. Let `testValue` be `? GetValue(testRef)`.
      3. If `ToBoolean(testValue)` is false, return `iterationResult`.
   2. Let `result` be `Completion(Evaluation of stmt)`.
   3. If `LoopContinues(result, labelSet)` is false, return `? UpdateEmpty(result, iterationResult)`.
   4. If `result.[[Value]]` is not empty, set `iterationResult` to `result.[[Value]]`.
   5. Perform `? CreatePerIterationEnvironment(perIterationBindings)`.
   6. If `increment` is not empty:
      1. Let `incRef` be `? Evaluation of increment`.
      2. Perform `? GetValue(incRef)`.

### 2.3 `CreatePerIterationEnvironment`

1. If `perIterationBindings` has any elements:
   1. Let `lastIterationEnv` be the running execution context's `LexicalEnvironment`.
   2. Let `outer` be `lastIterationEnv.[[OuterEnv]]`.
   3. Assert: `outer` is not null.
   4. Let `thisIterationEnv` be `NewDeclarativeEnvironment(outer)`.
   5. For each `name` in `perIterationBindings`:
      1. Perform `! thisIterationEnv.CreateMutableBinding(name, false)`.
      2. Let `lastValue` be `? lastIterationEnv.GetBindingValue(name, true)`.
      3. Perform `! thisIterationEnv.InitializeBinding(name, lastValue)`.
   6. Set the running execution context's `LexicalEnvironment` to `thisIterationEnv`.
2. Return `unused`.

### 2.4 How the loop variable is copied

- A new declarative environment is created whose `[[OuterEnv]]` is the **outer of the previous iteration environment**, not the previous environment itself.
- For the first call, `lastIterationEnv == loopEnv`, so `outer == oldEnv` (the environment enclosing the loop).
- Each per-iteration binding is created as a mutable binding and initialized from `lastIterationEnv.GetBindingValue(name, true)`.
- Therefore every iteration gets its own binding with the current value, while the outer chain still reaches the enclosing function/global environment.
- Because the new environment's outer skips `loopEnv` (and all prior per-iteration environments), closures capture exactly one iteration's value and do not accidentally observe later mutations through the parent chain.

### 2.5 Continue / update / iteration interaction

- `CreatePerIterationEnvironment` is called twice per successful iteration: once before the first `test`, and once after the body but before `increment`.
- On `continue`:
  - The statement evaluation yields a continue completion.
  - `LoopContinues(continueCompletion, labelSet)` is true for a matching continue, so execution does not return early.
  - Step 5 (`CreatePerIterationEnvironment`) still runs, copying the current loop variable value into a fresh environment.
  - Step 6 (`increment`) then runs in that fresh environment.
  - Thus `continue` does **not** skip the update expression; this matches `for` semantics.
- On `break`, `return`, or `throw`:
  - `LoopContinues` is false, so `ForBodyEvaluation` returns immediately via `UpdateEmpty`.
  - No `CreatePerIterationEnvironment` and no `increment` is performed.
  - The abrupt completion propagates; `ForLoopEvaluation` restores `LexicalEnvironment` to `oldEnv`.
- On a failing `test`:
  - `ForBodyEvaluation` returns `iterationResult` before creating another environment.
- On an abrupt completion from `test` or `increment`:
  - The `?` propagates the completion out of `ForBodyEvaluation`; no further per-iteration environment is created.

### 2.6 Closure capture

- A function created during the body stores the current `LexicalEnvironment` as its `[[Environment]]`.
- During the body, the current environment is a per-iteration environment (for `let`), so each closure captures a distinct binding.
- Outer variables are resolved through `[[OuterEnv]]` to `oldEnv` (or the enclosing function environment), so they remain shared as expected.

## 3. `for-in` / `for-of` / `for-await-of`

### 3.1 `ForInOfLoopEvaluation` and `ForIn/OfBodyEvaluation`

For lexical declarations (`for (let/const x in/of ...)`), `lhsKind` is `lexical-binding`. In `ForIn/OfBodyEvaluation`:

1. For each iteration, after obtaining `nextValue`:
   - `iterationEnv` is `NewDeclarativeEnvironment(oldEnv)`.
   - `ForDeclarationBindingInstantiation(lhs, iterationEnv)` creates the binding(s) in `iterationEnv`.
   - `LexicalEnvironment` is set to `iterationEnv`.
   - If destructuring, `ForDeclarationBindingInitialization` initializes the binding(s) with `nextValue`; otherwise `InitializeReferencedBinding` sets the single binding.
   - `stmt` is evaluated in `iterationEnv`.
   - On abrupt completion or loop termination, `LexicalEnvironment` is restored to `oldEnv`.

Key points:
- Unlike classic `for`, there is **no** `CreatePerIterationEnvironment` sharing values between environments. Each iteration creates a brand-new `iterationEnv` directly from `oldEnv`.
- This applies to both `let` and `const` lexical bindings in `for-in`/`for-of`.
- `var` and assignment forms (`for (x in ...)`, `for (var x in ...)`) use `lhsKind` `assignment`/`var-binding` and do **not** create a new `iterationEnv`; the binding is shared.
- Destructuring patterns bind all names in the same `iterationEnv`.
- `using` / `await using` declarations create a disposable binding in `iterationEnv` and dispose resources when the iteration body completes.

### 3.2 `for-await-of`

`for await` uses `async-iterate`; the same per-iteration `iterationEnv` is created before evaluating the body. `await` inside the body suspends and resumes with the same execution context and `LexicalEnvironment`, so the per-iteration binding remains available across suspension.

## 4. Differences summary

| Construct | Lexical binding | Per-iteration env? | Shared binding? |
|---|---|---|---|
| `for (let x; ...; ...)` | mutable | yes, via `CreatePerIterationEnvironment` | no |
| `for (const x; ...; ...)` | immutable | no (`perIterationLets` empty) | single `loopEnv` binding |
| `for (var x; ...; ...)` | var | no | function/global env |
| `for (let x in/of ...)` | mutable | yes, fresh `iterationEnv` each iteration | no |
| `for (const x in/of ...)` | immutable | yes, fresh `iterationEnv` each iteration | no |
| `for (var x in/of ...)` | var | no | function/global env |
| `for (x in/of ...)` (assignment) | assignment | no | existing binding |

## 5. TDZ implications

- In `ForLoopEvaluation`, bindings are created in `loopEnv` with `CreateMutableBinding`/`CreateImmutableBinding` before the initializer is evaluated. The binding exists but is uninitialized until the `LexicalDeclaration` evaluation runs; access before initialization throws `ReferenceError` (TDZ).
- `CreatePerIterationEnvironment` calls `CreateMutableBinding(name, false)` then `InitializeBinding(name, lastValue)`. The binding is initialized immediately from the previous value, so there is no TDZ window in the per-iteration environment.
- `GetBindingValue(name, true)` (strict) is used to read the previous value; if the previous binding were uninitialized, this would throw. In practice the first previous environment is `loopEnv`, whose binding has been initialized by the declaration.
- `const` loop variables in `loopEnv` are immutable; per-iteration environments are not created for them. A `const` loop whose increment attempts to reassign the variable fails with a `TypeError` rather than creating a new binding.
- Closures capturing a per-iteration environment observe an initialized binding, so no TDZ error occurs when the closure is invoked later.
- Early error: `BoundNames` of the lexical declaration may not also occur in `VarDeclaredNames` of the statement, preventing a `var` declaration in the body from colliding with the loop's lexical binding.

## 6. Implementation notes for Bang! runtime

- Per-iteration environment creation must happen on the `continue` path as well as the normal path; otherwise the update expression and next iteration use a stale/shared environment.
- Abrupt completions (`break`, `return`, `throw`) must skip per-iteration creation and restore `LexicalEnvironment`.
- `for-in`/`for-of` lexical bindings require a fresh environment per iteration, created before the body and disposed after.
- GC must traverse `Environment.[[OuterEnv]]` chains when marking closures that capture per-iteration environments; otherwise outer bindings may be collected.
