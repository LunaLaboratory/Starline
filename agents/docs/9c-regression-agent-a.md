# 9C Regression (Agent A, Test262)

Scope: identify Test262 tests that pass in the 9A-2.4 baseline (1120 pass) but fail after Phase 9C (1118 pass). Read-only investigation; no edits to vm.rs/compiler.rs/gc.rs.

Method:
- Ran `dev/bang-runtime/scripts/test262.sh` (default TEST262_DIRS) on current code (commit 89d6d52c) and on 9A-2.4 baseline (commit ce88dc0a) via WSL Ubuntu-24.04.
- Compared FAIL lists to derive pass-set diff.

Results:
- Baseline (9A-2.4): pass=1120, fail=115, skip=485
- Current (9C): pass=1118, fail=117, skip=485
- Net: -2 pass, +2 fail.

Pass -> fail (5 tests), all in `test/language/statements/continue/`:
All five now hang (timeout, rc=124) under `run_file --test262` where the baseline returned rc=0.

1. test/language/statements/continue/nested-let-bound-for-loops-inner-continue.js
   error: timeout (rc=124) — no output (hang)
2. test/language/statements/continue/nested-let-bound-for-loops-labeled-continue.js
   error: timeout (rc=124) — no output (hang)
3. test/language/statements/continue/nested-let-bound-for-loops-outer-continue.js
   error: timeout (rc=124) — no output (hang)
4. test/language/statements/continue/no-label-continue.js
   error: timeout (rc=124) — no output (hang)
5. test/language/statements/continue/shadowing-loop-variable-in-same-scope-as-continue.js
   error: timeout (rc=124) — no output (hang)

Fail -> pass (3 tests), offsetting the count:
- test/language/statements/while/S12.6.2_A4_T2.js
- test/language/statements/while/S12.6.2_A4_T3.js
- test/language/statements/while/S12.6.2_A4_T4.js

Observation: regressions involve continue statements over let-bound for loops / per-iteration environments, consistent with 9C per-iteration EnterBlock/ExitBlock handling around continue (continue path likely fails to execute the matching ExitBlock, causing an infinite loop). See Agent B's parallel finding.

Note: task wording assumed 2 regressed tests; actual pass->fail movement is 5, offset by 3 newly-passing tests for a net -2.
