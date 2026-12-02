# RegExp root-cause detail: `regexp-exec-test` / `regexp-match-semantics`

- generated: 2026/12/02/(utc+9)/18/09/19
- agent: flash32
- analysis type: read-only root-cause refinement of two Test262 failure families
- machine-readable companion: `agents/docs/regexp-root-cause-detail.json`

## 1. Scope and provenance

| item | value |
|------|-------|
| Source dataset | `dev/bang-runtime/reports/reeval-integrated-20261130/test262-failure-classification.json` |
| Dataset generated | 2026/11/30/(utc+9)/21/15/32 |
| Source report | `dev/bang-runtime/reports/reeval-integrated-20261130/test262-regexp.md` (2026/11/30/14:17) |
| Families | `regexp-exec-test` (252), `regexp-match-semantics` (90) |
| Failures analysed | 342 (all marked `genuine_engine_failure`, `confidence: medium` upstream) |
| Method | Upstream classification is a path/detail heuristic. Here each failure was regrouped by its `detail_excerpt` error signature, cross-checked against the actual Test262 sources under `/mnt/d/test262`, and reproduced with read-only engine probes. |

The upstream recommended changes for these families ("align exec/test Array result construction" / "align @@match/@@replace/@@split/@@search result construction") are only partly correct. The largest single cause is **not in the RegExp engine at all**.

## 2. Top causes at a glance

| rank | id | family | count | share | true owner |
|------|----|--------|-------|-------|------------|
| 1 | RC01 | regexp-exec-test | 212 | 84.1% | **Array object model** (named property definition) |
| 2 | MC01 | regexp-match-semantics | 51 | 56.7% | RegExp builtin wrapper (abrupt completion) |
| 3 | RC03 | regexp-exec-test | 14 | 5.6% | RegExp engine (receiver brand check) |
| 4 | RC02 | regexp-exec-test | 13 | 5.2% | RegExp engine (result construction for numeric input) |
| 5 | MC02 | regexp-match-semantics | 19 | 21.1% | RegExp builtin wrapper (ToString coercion) |
| 6 | MC03 | regexp-match-semantics | 13 | 14.4% | RegExp builtin wrapper (global / split advance) |
| 7 | RC04 | regexp-exec-test | 6 | 2.4% | Shared `Set` / primitive write |
| 8 | MC04 | regexp-match-semantics | 5 | 5.6% | RegExp builtin wrapper (receiver validation) |
| 9 | RC05 | regexp-exec-test | 4 | 1.6% | Shared `ToString` / abrupt completion |
| 10 | RC06 / MC05 / MC06 | both | 3 / 1 / 1 | — | misc / harness artifact |

RC01 and MC01 are **cross-family common causes**: clearing them also reduces failures outside these two families.

## 3. `regexp-exec-test` (252) — detailed causes

### RC01 — Array named-property definition is silently dropped (212, 84.1%)

**Signature (212 tests):**

```
assert.sameValue failed: <n> !== undefined
  (The value of __executed.index is expected to equal the value of __expected.index)
```

**Mechanism.** The legacy Sputnik tests build their expected value with an Array literal and then attach named properties:

```js
var __executed = /1|12/.exec("123");
var __expected = ["1"];
__expected.index = 0;      // <- lost in starail-engine
__expected.input = "123";  // <- lost in starail-engine
assert.sameValue(__executed.index, __expected.index, ...);
```

The engine's `assert.sameValue` formats `actual !== expected` (`vm.rs:19379`), so `2 !== undefined` means the **exec result is correct** and the *fixture* is broken: `__expected.index` never came into existence. Assigning a non-canonical-numeric named property to an Array is a silent no-op, and `Object.defineProperty(arr, "index", ...)` throws `TypeError`. The same assignment on a plain object works.

**Verification (read-only, `starail-t262-target-reeval20261130` binary):**

```
/1|12/.exec("123")  -> index=0, input="123", instanceof Array=true
x = ["a"]; x.index = 42 -> x.index=undefined, ("index" in x)=false, descriptor=undefined
Object.defineProperty([], "index", {value:42,...}) -> TypeError: Object.defineProperty failed
o = {}; o.index = 7 -> o.index=7
```

**Affected paths.** 45 tests under `regexp/prototype/exec` plus 167 legacy `regexp/S15.10.2.*` paths. Examples: `prototype/exec/S15.10.6.2_A1_T1.js`, `S15.10.2.13_A1_T10.js`.

**Owner / fix.** Array object model, not RegExp. Fix ordinary (non-index) property definition on Array exotic objects in the shared property-definition path; add regressions for `arr.foo = v`, `Object.defineProperty(arr, "foo", ...)` and array-length interaction. This single defect likely explains comparable failures in other families too.

### RC02 — exec result is a plain object for non-string (numeric) input (13, 5.2%)

**Signature:** `false !== true (The result of evaluating (__executed instanceof Array) is expected to be true)`, in tests such as `S15.10.6.2_A1_T10.js` (`/1|12/.exec(1.01)`).

**Mechanism.** The numeric-input `ToString` path builds the match result through a plain-object builder. Keys (`0`, `groups`, `index`, `input`) and values are present, but `Array.isArray(result)` and `result instanceof Array` are both false.

**Verification:** `r = /1|12/.exec(1.01)` → `Array.isArray(r)=false`, `r instanceof Array=false`, `Object.keys(r)=["0","groups","index","input"]`, `r.index=0`. Affected: `S15.10.6.2_A1_T3/T4/T10-T15/T17-T21`.

**Fix.** Route all input coercion paths through one result-array creator. Note: the newer 2026-12-01 `starail-target-integration-round2` binary already returns an Array here — recheck the current build before patching.

### RC03 — Missing / wrong receiver brand check on exec and test (14, 5.6%)

**Signatures:** 8 × uncaught `bang error: RegExp expected`; 6 × `e instanceof TypeError === false`.

**Mechanism.** `exec`/`test` invoked with a non-RegExp receiver must throw a spec `TypeError`. The engine either produces an internal non-TypeError or no exception, so legacy tests catch their own `Test262Error` and observe the wrong class.

**Verification:** `function f(){}; f.exec = RegExp.prototype.exec; f.exec("msg")` → no exception on the reeval binary. Affected: `S15.10.6.2_A2_T1/T2/T3/T6/T8/T9/T10` and the matching `S15.10.6.3_A2_*` set.

**Fix.** One shared `RequireInternalSlot(RegExp)` guard for exec/test (and reuse it in the symbol methods, see MC04).

### RC04 — Sloppy primitive property write throws (6, 2.4%)

**Signature:** `TypeError: Cannot set property on Str(229)` / `Bool(false)`, or `プロパティアクセス不可: Bool(false)`.

Tests assign `.exec` onto a primitive receiver in non-strict code (must silently fail) before expecting a TypeError from the call. The assignment itself throws. Fix belongs in the shared `Set` / `Throw=false` path, not RegExp.

### RC05 — Input `ToString` swallows user exceptions (4, 1.6%)

**Signature:** `exec({toString(){throw "intostr"}})` returns `null`; `e` is `null`/`false` instead of `"intostr"`/`"invalof"`. The engine's lossy `ToString` catches the thrown value and substitutes a fallback. Overlaps the `abrupt-completion-propagation` family; fix the shared coercion helper and add `ReturnIfAbrupt` at the call site.

### RC06 — Residual cases (3, 1.2%)

Null dereference after a duplicate-named-groups regexp returns `null` (`Cannot read properties of null (reading '0'/'indices')`) plus one empty-match value mismatch (`S15.10.6.2_A12.js`). Triage individually after the bulk causes are cleared.

## 4. `regexp-match-semantics` (90) — detailed causes

### MC01 — Hook/accessor exceptions not propagated (51, 56.7%)

**Signature:** 49 × `Expected a Test262Error/CustomError/TypeError to be thrown but no exception was thrown at all`, 2 × `Expected a Test262Error but got a TypeError`.

**Mechanism.** The shared `@@match`, `@@replace`, `@@search`, `@@split` and `@@matchAll` wrappers do not propagate abrupt completions from: an overridden `exec`, getters for `global`/`unicode`/`flags`, getters on the exec result (`index`, `length`, `0`, captures, `groups`), `ToString` of replacement/captures/arguments, and `isRegExp`/`hasInstance` hooks.

**Verification:** with a custom `r.exec = function(){ throw ... }`, `r[Symbol.match]('a')` throws nothing; with an exec result whose `index` getter throws, `r[Symbol.replace]('a','b')` throws nothing. Confirmed against real tests `Symbol.match/exec-err.js` and `Symbol.replace/result-get-index-err.js`.

**Fix.** Centralize `GetMethod` / `Call` / `Get` / `ToString` in one set of symbol-method helpers with strict `ReturnIfAbrupt`, and validate the exec result type before use. This is the single highest-leverage RegExp-side fix.

### MC02 — Result components used without ToString coercion (19, 21.1%)

**Signatures:** `[object Object]tring !== toString valuetring`, `[]b !== [toString value]b`, `undefined !== number`, `'' !== foo[toString value]bar`.

`@@replace` concatenates raw fetched objects for matched text, captures and replacement values instead of applying spec `ToString`; `@@match`/`@@split` expose raw object values for similarly coerced arguments. Examples: `Symbol.replace/arg-1-coerce.js`, `Symbol.replace/result-coerce-capture.js`, `Symbol.split/coerce-string.js`, `Symbol.match/coerce-arg.js`.

### MC03 — Global lastIndex / empty-match advance and split limits (13, 14.4%)

**Signatures:** `2 !== 0` (`str-empty-match`), `5 !== 3` (`str-adv-thru-empty-match`), `1 !== 2` (`last-index-exceeds-str-size`), `1 !== 0` (`limit-0-bail`), `0 !== 1` (`exec-invocation`), `fg !== d` (`str-limit-capturing`), `XXXXX !== abcXe` (`g-pos-*`).

**Verification:** `/(?:)/[Symbol.split]('')` returns `["",""]` (length 2) where the spec requires `[]`. Global `@@match` does not invoke a custom `exec` (0 calls vs expected 1). Fix with a shared advance-state machine covering Unicode-aware empty-match advancement and limit handling.

### MC04 — Wrong error class for non-RegExp receivers (5, 5.6%)

`RegExp expected` on `this-val-non-obj.js` cases, and `TypeError: RegExp.prototype[Symbol.matchAll] requires a RegExp` where a different class/timing is expected. Reuse the RC03 brand-check helper in all five symbol methods.

### MC05 — Harness artifact, not an engine bug (1, 1.1%)

`Symbol.replace/coerce-global.js` calls `print()`, which the v2 generated harness prelude does not define (`ReferenceError: print is not defined`). Add `print = console.log` to the prelude or exclude the case; do not schedule an engine fix. The upstream `genuine_engine_failure` disposition should be revised for this test.

### MC06 — Other single-case mismatches (1, 1.1%)

`assert.notSameValue failed: both null` in `Symbol.match/coerce-arg.js` is already covered by the MC02 coercion defect but kept separate by the deterministic classifier; no additional root cause is indicated.

## 5. Verification record

Read-only commands only; no engine source was modified.

- Python grouping over the classification JSON: `agents/temp/regexp_detail_analysis.py`, `agents/temp/regexp_group_dump.py` (temp files, not committed).
- Engine probes through `run_file`: `agents/temp/regexp_probe{,2,3}.js` on the `starail-t262-target-reeval20261130` binary (2026-11-30 01:32), which reproduces the report signatures exactly.
- Real Test262 files run with `--test262`:
  - `prototype/exec/S15.10.6.2_A1_T10.js` → `false !== true (... instanceof Array ...)`
  - `prototype/Symbol.match/coerce-arg.js` → `assert.notSameValue failed: both null`
  - `prototype/Symbol.match/exec-err.js` → error not thrown
  - `prototype/Symbol.split/str-empty-match.js` → `2 !== 0`

The newer `starail-target-integration-round2` binary (2026-12-01 04:33) already fixes RC02, RC03 and the MC02 `coerce-arg` case, but still exhibits RC01, RC04, MC01 and MC03. Re-run the classification before scheduling work so the counts are not stale.

## 6. Re-triage recommendation

1. **Reassign ownership before scheduling.** RC01 is an Array object-model defect; RC04/RC05 are shared abstract-operation defects. Only RC02/RC03/RC06 and MC01–MC04 are genuinely RegExp-owned.
2. **Fix RC01 first.** It is one shared property-definition change with the largest cross-family payoff.
3. **Fix MC01 second.** One shared abrupt-completion wrapper change clears over half of `regexp-match-semantics`.
4. **Exclude MC05** from engine-work planning (harness prelude).
5. **Refresh the dataset** — the 2026-11-30 snapshot predates a binary rebuild that already removed several of the reported signatures.
