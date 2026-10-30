# Binding Resolution Regression Tests

Created independent regression tests under `dev/bang-runtime/tests/local/`.
Run with bang binary (`run_file` example) / spec.sh. All pass.

| Test file | Scenario | Expected output | Result |
|---|---|---|---|
| binding_tdz.js | TDZ: access before init | ReferenceError: Cannot access 'x' before initialization | PASS |
| binding_typeof.js | typeof undeclared -> "undefined"; typeof TDZ -> ReferenceError | undefined / ReferenceError: Cannot access 'tdzVar' before initialization | PASS |
| binding_const.js | const reassignment -> TypeError | TypeError: Assignment to constant variable 'c' | PASS |
| binding_let_init.js | let without initializer -> undefined | undefined | PASS |
| binding_parent_env.js | parent env resolution (nested function accessing outer let) | 5 | PASS |
| binding_closure.js | closure capture (basic) | 1 / 2 | PASS |
| binding_generator.js | generator suspend/resume with lexical bindings | 0 / 1 / 11 | PASS |

Command used:
`wsl bash scripts/spec.sh` (local subset) -> all PASS.
