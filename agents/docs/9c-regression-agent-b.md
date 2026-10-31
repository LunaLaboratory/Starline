# 9C Regression (Agent B, Test262 pass-set diff)

Scope: compare Test262 pass sets between 9B HEAD (commit 5e3a293b) and 9C HEAD (commit 89d6d52c / feat 1841c0d9). Read-only; no edits to vm.rs/compiler.rs/gc.rs.

Method:
- Worktrees created at `C:\Users\neko-\AppData\Local\Temp\wt-9b` (9B) and `.../wt-9c` (9C).
- Ran `dev/bang-runtime/scripts/test262.sh` scope (default TEST262_DIRS) with a pass-name-recording runner; binary `run_file --test262`.
- Test262 checkout: `/home/nekomakura/test262` (WSL).

Results:
- 9B: pass=1120, fail=115, skip=485
- 9C: pass=1118, fail=117, skip=485

Regressed (passed in 9B, failed in 9C): 5 tests, all `test/language/statements/continue/*`, all now hang (timeout rc=124) in 9C where 9B returned rc=0.

List:
1. test/language/statements/continue/nested-let-bound-for-loops-inner-continue.js
2. test/language/statements/continue/nested-let-bound-for-loops-labeled-continue.js
3. test/language/statements/continue/nested-let-bound-for-loops-outer-continue.js
4. test/language/statements/continue/no-label-continue.js
5. test/language/statements/continue/shadowing-loop-variable-in-same-scope-as-continue.js

Observation: All regressions are continue-statement tests involving let-bound for loops / per-iteration environments. Consistent with 9C per-iteration EnterBlock/ExitBlock handling around continue: the continue path likely fails to emit/execute the matching ExitBlock (or mis-targets the continuation), causing the loop env to never advance / infinite loop. Cross-reference Agent C finding on per-iteration EnterBlock/ExitBlock and continue target.

No other pass->fail movements (net -2 pass but 5 regressions implies 3 newly passing tests; not enumerated here).

Note: report generated; commit follows.
