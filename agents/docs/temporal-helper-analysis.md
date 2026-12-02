# `TemporalHelpers is not defined` — root-cause analysis

- agent: `flash32-14` (subagent, read-only investigation)
- date: 2026/12/02 (JST)
- worktree: `E:/starail/worktrees/flash32-14-temporal-helper-analysis` (HEAD `1efac01f`)
- scope: investigation only. **No engine, runner, manifest, or log files were modified.** The only written file is this document.
- primary evidence: `dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1/raw/01-temporal.tsv`

## Conclusion (root cause)

The failure is a **harness/runner policy mismatch**, not a defect in the Temporal implementation itself.

Commit `eb546cf3` ("amane: enable embedded harness includes in coverage runner (temporalHelpers etc.)", 2026/12/02 06:43 +0900) added `temporalHelpers.js` to the *shell-side* "supported include" allowlist in both `test262-common.sh` and `test262-coverage-run.sh`. That makes the coverage runner **execute** tests declaring `includes: [temporalHelpers.js]` instead of skipping them.

However, no corresponding prelude was ever added on the engine side:

- `crates/starail-engine/src/test262_harness.rs` neither lists `temporalHelpers.js` in `SUPPORTED_INCLUDES` nor vendors it in `push_helper_preludes`;
- `crates/starail-engine/test262-harness/` does not contain a `temporalHelpers.js` file at all;
- `run_file --test262` calls `run_source_test262()` → `preprocess()`, which prepends only generated JS preludes and never loads harness files from disk (`crates/starail-engine/src/capi.rs:61-79`).

Consequently the global `TemporalHelpers` (defined by upstream `harness/temporalHelpers.js` as `var TemporalHelpers = {...}` at line 38, with frontmatter `defines: [TemporalHelpers]`) is absent when the test body runs, and the test throws `ReferenceError: TemporalHelpers is not defined` before any Temporal semantics are exercised.

The frozen manifest is consistent with the engine, not with the shell runner: every one of the 1,476 wave-01 paths declaring this include carries `skip_reason: "harness:unsupported-include:temporalHelpers.js"`. The coverage-wave runner ignores the manifest's `skip_reason` field and re-derives the skip decision from its own hardcoded case list, which is where the two policies diverged.

## Evidence chain

| # | Location | Observation |
|---|---|---|
| 1 | `dev/bang-runtime/scripts/test262-coverage-run.sh:121-134` | Include loop has a hardcoded allowlist. Line 127 explicitly treats `temporalHelpers.js` (and `asyncHelpers.js`) as supported, so no skip is recorded. |
| 2 | `dev/bang-runtime/scripts/test262-coverage-run.sh:145` | The test is executed with `run_file --test262 "$f"`. The script never reads the manifest `skip_reason`; it reads only the category path list. |
| 3 | `dev/bang-runtime/scripts/test262-common.sh:129-145` | `t262_include_supported()` (v2 branch) likewise returns success for `temporalHelpers.js`/`asyncHelpers.js`. |
| 4 | `git show eb546cf3 -- <two scripts>` | Both allowlists were changed in the same commit by adding `temporalHelpers.js` and `asyncHelpers.js`. No engine/harness file was changed. |
| 5 | `dev/bang-runtime/crates/starail-engine/src/test262_harness.rs:26-48` | `SUPPORTED_INCLUDES` has no `temporalHelpers.js`, so `is_supported_include("temporalHelpers.js")` is `false`. |
| 6 | `dev/bang-runtime/crates/starail-engine/src/test262_harness.rs:546-565` | `push_helper_preludes()` vendors exactly 10 helpers (fnGlobalObject, nans, compareIterator, nativeErrors, testAtomics, proxyTrapsHelper, regExpUtils, deepEqual, testTypedArray, byteConversionValues). No temporal helper. |
| 7 | `dev/bang-runtime/crates/starail-engine/src/test262_harness.rs:569-613` | `preprocess()` injects `BASE_PRELUDE`, `V2_BASE_ADDITIONS`, optional propertyHelper/detach/isConstructor preludes, then the 10 helpers above. Nothing defines `TemporalHelpers`. |
| 8 | `dev/bang-runtime/crates/starail-engine/src/capi.rs:61-79` | `run_source_test262()` only runs the generated prelude; there is no filesystem include loader. |
| 9 | `dev/bang-runtime/crates/starail-engine/test262-harness/` | Directory contains 14 files (12 helpers + LICENSE + README); `temporalHelpers.js` is absent. |
| 10 | `D:\test262\harness\temporalHelpers.js` (upstream corpus `2a1ade3`) | `defines: [TemporalHelpers]` (line 6), `var TemporalHelpers = {` (line 38). Correct source exists in the corpus but is never loaded by `run_file`. |
| 11 | `dev/bang-runtime/test262-es2022-manifest.json` | `harness_policy: starail-test262-prelude-v1`. Entry `test/built-ins/Temporal/Duration/basic.js` has `includes: ["temporalHelpers.js"]` and `skip_reason: "harness:unsupported-include:temporalHelpers.js"`. `test262_manifest.rs:652-659` generates this reason from `is_supported_include()`. |
| 12 | `.../coverage-wave1/coverage-summary.md:41` | 01-temporal: 0 pass / 4606 fail / 0 skip. The manifest-declared skips were not applied. |
| 13 | `.../coverage-wave1/skip-reasons.tsv` and `coverage-summary.md:52-81` | No `harness:unsupported-include:temporalHelpers.js` skip appears for wave-01, confirming the manifest policy was bypassed. |

## Impact quantification (wave-01 raw TSV, 4,606 rows)

| class | count | cause |
|---|---:|---|
| `ReferenceError: Temporal is not defined` | 3,960 | Separate engine feature gap: the `Temporal` global is not implemented. Not addressed by this analysis. |
| `ReferenceError: TemporalHelpers is not defined` | **216** | The harness defect analysed here. All 216 paths declare `includes: [temporalHelpers.js]` in the frozen manifest. |
| Cascading `Test262Error` / other `ReferenceError` messages | ~430 | Mostly downstream of the two missing globals. |

- 1,476 wave-01 paths declare `temporalHelpers.js` in their frontmatter; all 1,476 are marked `harness:unsupported-include:temporalHelpers.js` (skip) in the frozen manifest.
- Of those 1,476 executed paths: 1,229 fail first on `Temporal is not defined`, 216 fail first on `TemporalHelpers is not defined`, 31 fail with other assertion/ReferenceError messages.
- Therefore fixing only the helper would remove 216 harness-attributable failures but would **not** make 01-temporal pass (the `Temporal` global is still absent). The dominant 3,960 failures remain an engine feature gap.

## Secondary observation

`coverage-summary.md:9` and `REPRODUCIBILITY.md:9` label the wave with harness policy `starail-test262-prelude-v1`, but `test262-coverage-run.sh:145` hardcodes `--test262` (the v2 preprocess path) and never consults `T262_HARNESS_POLICY`. `REPRODUCIBILITY.md:13` also states the frozen manifest was not changed. The report's policy label is therefore metadata only; actual execution used the v2 prelude, which still lacks the helper. This does not change the root cause but makes reports harder to reconcile.

## Fix options (not applied — parent session decides)

1. **Restore policy consistency (minimal, recommended until the helper is really embedded).** Remove `temporalHelpers.js` (and `asyncHelpers.js`, which has no prelude either and is currently masked by the `flag:async` skip) from the allowlists in `test262-common.sh:137-144` and `test262-coverage-run.sh:127`. These paths then skip exactly as the frozen manifest says. This changes no engine semantics and removes 216 harness-attributable failures from the failure counts.
2. **Actually embed the helper (large, no conformance gain today).** Vendor `harness/temporalHelpers.js` into `crates/starail-engine/test262-harness/`, register it in `SUPPORTED_INCLUDES` and `push_helper_preludes` (`preprocess` only), then regenerate the manifest and reports under a new harness-policy id. The helper relies on `Symbol.species`, `Symbol.iterator`, `Temporal`, and modern syntax, so it is likely to need further runner work; with no `Temporal` global, all 1,476 tests would still fail. Do not do this as a quick fix.
3. **No change.** Leaving the mismatch mislabels a harness defect as an engine failure and keeps the wave-01 result (0/4606) misleading.

## Reproduction of the investigation (read-only)

```powershell
# all commands run from the worktree root
git log --oneline -S 'temporalHelpers.js' -- dev/bang-runtime/scripts/test262-common.sh dev/bang-runtime/scripts/test262-coverage-run.sh
git show eb546cf3 -- dev/bang-runtime/scripts/test262-common.sh dev/bang-runtime/scripts/test262-coverage-run.sh
Select-String -Path 'dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1/raw/01-temporal.tsv' -Pattern 'TemporalHelpers is not defined' | Measure-Object
Get-Content 'D:\test262\test\built-ins\Temporal\Duration\basic.js' -TotalCount 16
```

All findings above come from reading the corpus, manifest, harness source, shell scripts, git history, and the already-generated TSV reports. No test or build was run, and no engine code was modified.
