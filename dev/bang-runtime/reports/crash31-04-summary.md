# crash31-04 Test262 language-subset summary

- Baseline: prebuilt `run_file` at `e3e2a36b` (crash30-10 merge preview).
- Post-fix: rebuilt `run_file` from this branch with the same runner policy.
- Generator/iteration-env were re-run at 20s/file after the first post-fix run showed
  9 spurious timeouts while the shared cargo slot was saturated; the re-run matches the
  baseline exactly. The re-run counts are used below.

| subset | baseline pass/fail/skip | post-fix pass/fail/skip | delta pass | delta fail |
|--------|-------------------------|-------------------------|-----------:|-----------:|
| strict | 241/94/0 | 245/90/0 | +4 | -4 |
| eval | 73/222/52 | 76/219/52 | +3 | -3 |
| with | 120/55/6 | 122/53/6 | +2 | -2 |
| class | 331/84/15 | 331/84/15 | +0 | +0 |
| generator | 364/167/25 | 364/167/25 | +0 | +0 |
| iteration-env | 336/69/4 | 336/69/4 | +0 | +0 |
| **total** | **1465** | **1474** | **+9** | **-9** |

## Tests fixed (9)

- strict: `directive-prologue/10.1.1-5-s`, `-8-s`, `-11-s`, `-14-s` (strict reserved-word early errors).
- eval: `direct/cptn-nrml-empty-for`, `indirect/cptn-nrml-empty-for` (for-init completion),
  `direct/strict-caller-function-context` (strict inheritance).
- with: `cptn-nrml` (empty body completion), `cptn-abrupt-empty` (abrupt completion).

## No regressions

Class, generator and iteration-env subsets are unchanged after the timeout-controlled re-run.

## Verification blocker

The full `cargo test -j 1 --no-fail-fast` run could not link the build-script-generated
test `object_create_prototypes`: `failed to create output directory
/home/nekomakura/.cache/zig/tmp/...: ReadOnlyFileSystem`. This is an environment/zig
cache issue unrelated to the changed files (no source from this lane is involved).
