# ES2022 Test262 manifest / negative validation (crash31-20)

- Date: 2026/11/30
- Author: [crash31-20](../../../agents/list/crash31-20.md)
- Branch: `crash31/20-t262-manifest-negative` @ `fa1d97c3`
- Scope: frozen ES2022 per-test manifest, manifest hash, skip reasons, and
  negative `phase` / error-class validation. **No engine semantics changes.**

## 1. What was added

| File | Role |
|---|---|
| `crates/starail-engine/src/test262_manifest.rs` | Frontmatter parser, feature-config scope classifier, negative validation, staged observation, canonical JSON, SHA-256, skip reasons, unit tests |
| `crates/starail-engine/examples/t262_manifest.rs` | Generates the frozen manifest JSON from a test262 checkout |
| `crates/starail-engine/examples/run_file.rs` | Adds `--test262-negative <file>` (staged phase/class observation) |
| `scripts/test262-common.sh` | Opt-in `T262_STRICT_NEGATIVE=1` compares observation with frontmatter expectation |
| `scripts/README-test262.md` | Documents the opt-in policy |
| `dev/bang-runtime/test262-es2022-manifest.json` | Generated artifact (canonical JSON; its hash is the freeze hash) |

Nothing under `src/` that implements JavaScript semantics was modified:
`test262_manifest.rs` only *calls* the existing parser, compiler and VM entry
points. `run_file` is an example binary, not the engine.

## 2. Scope rules

1. **Corpus / harness freeze** - the manifest records the corpus commit,
   harness policy id and feature-config source. Re-running with the same three
   inputs must reproduce a byte-identical manifest.
2. **Feature config** - `test/config/features.json` is preferred when present;
   otherwise `features.txt` is parsed by section:
   - `## Proposed language features` -> `feature:proposal`, out of scope.
   - `## Test-Harness Features` -> in scope (harness-only flags).
   - `## Standard language features` -> in scope, except the curated
     `POST_ES2022_STANDARD_FEATURES` list (ES2023+), which yields
     `feature:post-es2022`.
   - `Intl.*` / `Intl-*` / `intl-*` -> `feature:intl-separate-gate` (ECMA-402 is
     a separate gate per the ES2022 plan).
3. **Runner gaps** - unsupported `includes:` yield
   `harness:unsupported-include:<name>`; `module` / `async` flags yield
   `flag:<name>`. These are recorded per test, not silently dropped.
4. **Negative tests** - `negative: phase:` must be one of `parse`, `early`,
   `resolution`, `runtime` (`resolution` is the Test262 phase for module
   linking/instantiation errors); `negative: type:` must be a recognised error
   constructor. Bad values become `negative:unknown-phase`,
   `negative:unknown-error-class`, etc., and the test is listed with a skip
   reason.
5. **Phase observation** - `observe_negative()` runs parse, then compile, then
   VM in separate stages. The stage that fails is the observed phase; the
   error string is classified by its `<Class>:` prefix. A strict runner pass
   requires both phase and class to match the frontmatter expectation.

Known limitation: the engine reports errors as strings, so error-class
classification relies on the `<Class>:` prefix. Early errors that the compiler
does not detect are observed at runtime (or not at all); they are visible in
the report as phase/class mismatches rather than being silently counted as
passes under `T262_STRICT_NEGATIVE=1`. This is a runner-visibility improvement,
not an engine-semantics change.

## 3. Reproduction

All cargo invocations go through the shared crash30 build slot:

```bash
ROOT=/mnt/e/starail/worktrees/crash31-20-t262-manifest-negative
export CARGO_TARGET_DIR=/mnt/e/starail-target-crash31-20-t262-manifest-negative
SLOT=/mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh
cd "$ROOT/dev/bang-runtime/crates/starail-engine"
bash "$SLOT" cargo test -j 1 --lib test262_manifest
bash "$SLOT" cargo build -j 1 --example t262_manifest --example run_file

bash "$ROOT/agents/temp/gen_manifest.sh"   # generate + determinism check
```

## 4. Results (final)

### Verification

| Check | Result |
|---|---|
| `cargo test -j 1 --lib test262_manifest` (via crash30 slot) | **17 passed / 0 failed** (424 other lib tests filtered) |
| `cargo build -j 1 --example t262_manifest --example run_file` | OK |
| Manifest regeneration against the same inputs | **byte-identical** |
| Frozen artifact parses as JSON | OK |
| Engine source changes | **none** |

All cargo/rustc invocations went through `crash30_cargo_slot.sh`. Because the
WSL `$HOME` mount became read-only mid-session, the shared script's Zig `cc`
wrapper failed at link time; the slot was still used for serialization, with
`PATH=/usr/bin:/bin:/home/nekomakura/.cargo/bin` set inside the slot so rustc
linked with system gcc. This is an environment issue, not a code change.

### Published manifest

| Field | Value |
|---|---|
| Artifact | `dev/bang-runtime/test262-es2022-manifest.json` (14,430,734 bytes) |
| Corpus | `/mnt/d/test262` @ `2a1ade303f72d3de80565c921d685222405c32ce` |
| Harness policy | `starail-test262-prelude-v1` |
| Feature config | `features.txt` |
| **Manifest hash** | `f2cf3112654e1953761c5e33667bd612d10bbb4f324683f5d39f8e7935269e9e` |
| ES2022 in-scope tests | 47,463 |
| Runnable under frozen policy | 36,535 |
| Excluded (post-ES2022 / Intl / proposals) | 6,632 |
| Tests with a skip reason | 17,560 |
| Negative tests | 4,278 |
| Negative expectation validation failures | **0** |

Skip-reason histogram (first reason per test):

| Reason | Count |
|---|---:|
| `feature:intl-separate-gate` | 2,453 |
| `feature:post-es2022` | 3,348 |
| `feature:proposal` | 831 |
| `flag:async` | 4,945 |
| `flag:module` | 628 |
| `harness:unsupported-include` | 5,355 |

The feature-related counts sum to the 6,632 excluded tests; the runner-gap
counts sum to 10,928, giving 47,463 - 10,928 = 36,535 runnable tests.

### Negative phase / error-class observations

Expectations recorded in the manifest: 4,218 `parse`/`SyntaxError`,
22 `resolution`/`SyntaxError`, and 38 runtime cases across `Test262Error`,
`ReferenceError`, `SyntaxError`, `TypeError`, `EvalError` and `RangeError`.
All 4,278 expectations validate against the allowlists (phase ∈ parse / early /
resolution / runtime; error class ∈ the recognised constructor set).

Sample observation with `--test262-negative`:
`test/language/arguments-object/10.5-1gs.js` expects `parse`/`SyntaxError` but
the current engine reports `runtime`/`ReferenceError`. Under
`T262_STRICT_NEGATIVE=1` this is recorded as a phase/class mismatch instead of
being counted as a pass by the old "any error = pass" policy. The default
policy is unchanged so existing baselines stay comparable.

### Corrections made during verification (self-reported)

1. First generated canonical JSON contained `,,` after
   `excluded_post_es2022`; it was byte-stable but invalid JSON. Fixed and a
   regression assertion added. Its hash (`9fca3b41...`) is superseded.
2. First manifest flagged 22 module tests as `negative:unknown-phase` because
   `resolution` was missing from the phase allowlist. A corpus-wide probe
   confirmed only `parse` / `runtime` / `resolution` occur; `resolution` was
   added with a unit test. Its hash (`73d65eea...`) is superseded.
3. Only the hash published above (`f2cf3112...`) is current.
