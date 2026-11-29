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
   `runtime`; `negative: type:` must be a recognised error constructor. Bad
   values become `negative:unknown-phase`, `negative:unknown-error-class`,
   etc., and the test is listed with a skip reason.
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

## 4. Results

(pending generation; filled below)
