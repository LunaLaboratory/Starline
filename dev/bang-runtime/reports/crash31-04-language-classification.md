# Test262 language-subset failure classification (crash31-04 baseline)

- Engine: `starail-engine` `run_file --test262` at `e3e2a36b` (crash30-10 merge preview).
- Subsets: language directive-prologue/global-code/function-code/identifier-resolution,
  eval-code, statements/with, class (strict-mode/early-errors/definition/subclass/element-syntax),
  generators, for-in/let/block-scope.
- Policy: negative tests pass when an error is raised; harness include/flag skips unchanged.
- Classification is keyword-based on the report's failure line; a single failure may have
  several root causes, so buckets are indicative rather than exhaustive.

| subset | FAIL | harness/builtin gap | strict early error | with environment | eval / with completion | per-iteration environment | strict semantics | class semantics | generator semantics | other |
|--------|-----:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| strict | 94 | 27 | 11 | 0 | 7 | 0 | 13 | 0 | 0 | 36 |
| eval | 222 | 10 | 142 | 1 | 18 | 0 | 10 | 9 | 2 | 30 |
| with | 55 | 1 | 3 | 51 | 0 | 0 | 0 | 0 | 0 | 0 |
| class | 84 | 16 | 0 | 6 | 0 | 2 | 3 | 57 | 0 | 0 |
| generator | 167 | 11 | 4 | 8 | 2 | 0 | 0 | 14 | 128 | 0 |
| iteration-env | 69 | 1 | 0 | 0 | 4 | 15 | 0 | 2 | 0 | 47 |
| **total** | **691** | **66** | **160** | **66** | **31** | **17** | **26** | **82** | **130** | **113** |

## Representative failures

- [strict / harness/builtin gap] FAIL `test/language/directive-prologue/10.1.1-32-s.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- [strict / other] FAIL `test/language/directive-prologue/set-accsr-runtime.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError but got a String
- [strict / harness/builtin gap] FAIL `test/language/directive-prologue/10.1.1-29-s.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- [strict / harness/builtin gap] FAIL `test/language/directive-prologue/10.1.1-31-s.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- [strict / other] FAIL `test/language/directive-prologue/14.1-8-s.js`: bang error: assert failed:
- [strict / strict early error] FAIL `test/language/directive-prologue/10.1.1-5-s.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a SyntaxError to be thrown but no exception was thrown at all

- [eval / other] FAIL `test/language/eval-code/direct/non-definable-global-function.js`: bang error: assert failed:
- [eval / strict early error] FAIL `test/language/eval-code/direct/gen-func-expr-nameless-fn-body-cntns-arguments-lex-bind-declare-arguments-and-assign.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a SyntaxError to be thrown but no...
- [eval / strict early error] FAIL `test/language/eval-code/direct/async-gen-func-expr-fn-body-cntns-arguments-lex-bind-declare-arguments.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a SyntaxError to be thrown but no exception was...
- [eval / strict early error] FAIL `test/language/eval-code/direct/super-call-method.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a SyntaxError but got a ReferenceError
- [eval / strict early error] FAIL `test/language/eval-code/direct/async-gen-meth-a-preceding-parameter-is-named-arguments-declare-arguments.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a SyntaxError to be thrown but no exception ...
- [eval / other] FAIL `test/language/eval-code/direct/var-env-var-init-global-exstng.js`: bang error: assert failed: x should be an own property

- [with / with environment] FAIL `test/language/statements/with/set-mutable-binding-binding-deleted-with-typed-array-in-proto-chain-strict-mode.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError to be thrown but no ex...
- [with / with environment] FAIL `test/language/statements/with/S12.10_A1.6_T2.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- [with / with environment] FAIL `test/language/statements/with/S12.10_A1.10_T4.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- [with / with environment] FAIL `test/language/statements/with/S12.10_A1.8_T4.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- [with / with environment] FAIL `test/language/statements/with/S12.10_A1.3_T1.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- [with / with environment] FAIL `test/language/statements/with/S12.10_A1.5_T5.js`: bang error: 捕捉されなかった例外: Test262Error: #1: p1 === 1. Actual:  p1 ===a

- [class / strict semantics] FAIL `test/language/statements/class/strict-mode/arguments-callee.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- [class / class semantics] FAIL `test/language/statements/class/definition/prototype-getter.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- [class / class semantics] FAIL `test/language/statements/class/definition/setters-prop-desc.js`: bang error: assert failed: x descriptor should be enumerable=false
- [class / strict semantics] FAIL `test/language/statements/class/definition/methods-named-eval-arguments.js`: bang error: 捕捉されなかった例外: TypeError: ThrowTypeError
- [class / class semantics] FAIL `test/language/statements/class/definition/getters-prop-desc.js`: bang error: assert failed: x descriptor should be enumerable=false
- [class / class semantics] FAIL `test/language/statements/class/definition/prototype-property.js`: bang error: assert.sameValue failed: true !== false (The value of `descr.writable` is `false`)

- [generator / class semantics] FAIL `test/language/statements/generators/invoke-as-constructor.js`: bang error: generator 関数への new は未対応
- [generator / generator semantics] FAIL `test/language/statements/generators/dflt-params-abrupt.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- [generator / generator semantics] FAIL `test/language/statements/generators/dflt-params-ref-later.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError to be thrown but no exception was thrown at all
- [generator / generator semantics] FAIL `test/language/statements/generators/scope-paramsbody-var-open.js`: bang error: assert.sameValue failed: inside !== outside ()
- [generator / generator semantics] FAIL `test/language/statements/generators/length-dflt.js`: bang error: assert failed: length descriptor should be writable=false
- [generator / strict early error] FAIL `test/language/statements/generators/eval-var-scope-syntax-err.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a SyntaxError to be thrown but no exception was thrown at all

- [iteration-env / per-iteration environment] FAIL `test/language/statements/for-in/S12.6.4_A7_T2.js`: bang error: assert failed: Unexpected value: 'aa1baundefinedca3'
- [iteration-env / per-iteration environment] FAIL `test/language/statements/for-in/S12.6.4_A3.js`: bang error: 数値変換できません: Str(222)
- [iteration-env / eval / with completion] FAIL `test/language/statements/for-in/head-let-destructuring.js`: bang error: assert.sameValue failed: string !== undefined (binding is block-scoped)
- [iteration-env / eval / with completion] FAIL `test/language/statements/for-in/cptn-expr-abrupt-empty.js`: bang error: スタック不足
- [iteration-env / per-iteration environment] FAIL `test/language/statements/for-in/scope-head-lex-close.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError to be thrown but no exception was thrown at all
- [iteration-env / per-iteration environment] FAIL `test/language/statements/for-in/scope-body-lex-open.js`: bang error: assert.sameValue failed: i !== outside ()

## ES2022-relevant findings

1. **Strict early errors** — `public`/`implements`/`let` bindings, `eval`/`arguments`
   bindings and assignments, duplicate strict parameters are accepted. Fixed by the
   AST-level `validate_strict_stmts` pass (strictness inherited into nested functions).
2. **Completion values** — an empty `with` body kept the previous statement's value,
   and a `for` init expression leaked into `eval`'s result. Fixed by clearing the
   completion at `with` entry and after the `for` init, then requiring one on exit.
3. **Per-iteration environment** — `for-in`/`for-of` lexical bindings created one new
   environment per iteration without unwinding it on the normal/continue path; after
   the loop the stale binding shadowed the outer scope. Fixed by emitting `ExitBlock`
   on each iteration and patching `continue` through it.
4. Remaining bulk failures are dominated by missing builtins (`Function`, `$262`,
   global helpers) and generator/class feature gaps outside this lane's scope.
