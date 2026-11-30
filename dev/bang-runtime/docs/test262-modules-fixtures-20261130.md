# Test262 module-code: fixture resolution and failure classification (crash31-09)

## Problem

The pre-change `test262-modules.sh` inherited the shared category policy, which
skips every test carrying `flags: [module]`.  For `test/language/module-code`
that meant **598 skips** out of 755 files.  Of the remaining files that were
actually executed, most of the **107 failures** were runner artifacts rather
than engine bugs:

- `Module not found: ./foo_FIXTURE.js` — Test262 keeps module fixtures next to
  the test, but the engine has a flat specifier -> source registry with no
  filesystem loader.
- `Module not found: <module source>` / `<do not resolve>` — intentional virtual
  specifiers used by source-phase import negative tests.
- `ReferenceError: Function is not defined` — host-builtin gap in fixtures that
  call `Function`.

Consequently the old report could not distinguish a real module semantic
regression from a runner limitation.

## Runner changes

1. `capi::run_module_test262_file(path)` (new):
   - installs the Test262 host object,
   - preprocesses every sibling `.js` file with the generated harness prelude
     and registers it under both `./name.js` and `name.js`,
   - registers the entry file and evaluates it with `eval_module`,
   so relative fixture specifiers resolve without changing normal runtime
   module semantics.
2. `run_file --test262-module <file>` exposes it to the shell runner.
3. `scripts/test262-modules.sh` no longer skips `flags: [module]`; it selects
   module mode for module-flagged files and for files containing `import` /
   `export`, and keeps the ordinary Test262 path for script fixtures.
4. Failures are classified and reported in three buckets:
   - **runner artifact** (`artifact:fixture-resolution`,
     `artifact:virtual-specifier`, `artifact:host-builtin`),
   - **engine failure** (`engine:export-resolution`, `engine:tdz`,
     `engine:parse`, `engine:parse-await`, `engine:other`),
   - **negative expectation failure** (negative test that did not throw).
5. `$DONOTEVALUATE()` is now provided by the harness prelude so early-error
   tests fail loudly when they unexpectedly execute.

## ES2022 engine fixes

Module namespace exotic objects now follow the spec internal methods:

- `[[IsExtensible]]` returns `false` (previously consulted the generic object
  nonextensible set, so `Object.isExtensible(ns)` was `true`).
- `[[GetOwnProperty]]` reports string export names as **data** descriptors
  `{ value: <current binding value>, writable: true, enumerable: true,
  configurable: false }` (previously exposed the internal live-binding
  accessor descriptor).  `Symbol.toStringTag` keeps its immutable descriptor.
- `[[DefineOwnProperty]]` accepts a descriptor that requests no change to an
  existing export or to `@@toStringTag`, and rejects all other requests
  (previously rejected every descriptor, including `{}`).
- `[[Delete]]` rejects export names / `@@toStringTag` but allows absent keys.
- Module sources are parsed with a `"use strict"` directive so functions
  compiled from a module are strict (e.g. `delete ns.x` throws TypeError).
- Module early errors: duplicate exported names, duplicate import locals and
  `eval` / `arguments` import bindings are rejected at parse time.

## Regressions

- `tests/test262_module_fixtures.rs`: relative and bare fixture resolution,
  live binding through a resolved fixture, virtual-specifier classification,
  `$DONOTEVALUATE` guard, duplicate-export early error.
- `tests/modules_namespace_conformance.rs`: namespace data descriptor with
  live value, non-extensibility, define-property no-change/change behavior.

## Running

```bash
cd /mnt/e/starail/worktrees/crash31-09-modules-t262
TEST262_DIR=/mnt/d/test262 \
T262_RUN=/mnt/e/starail-target-crash31-09-modules-t262/debug/examples/run_file \
T262_NO_BUILD=1 \
bash dev/bang-runtime/scripts/test262-modules.sh
```

All cargo/rustc invocations go through `crash30_cargo_slot.sh` with the unique
target `/mnt/e/starail-target-crash31-09-modules-t262`.  During this run the
slot's zig `cc` wrapper was failing with a clang bus error, so the build used
`CC=/usr/bin/gcc RUSTFLAGS="-C linker=/usr/bin/gcc"` *through the same slot*.

## Measured delta (same `/mnt/d/test262` checkout)

| metric | before | after |
|--------|--------|-------|
| pass | 50 | 485 |
| fail | 107 | 218 |
| skip | 598 | 52 |
| module-mode files | 0 | 673 |

Of the 218 remaining failures, **35 are runner artifacts** (virtual specifier,
fixture resolution, host-builtin gap) and **1 is a negative-expectation
mismatch**; the remaining **182 are genuine engine failures** (25 TDZ, 18
parse, 15 export-resolution, 1 await-identifier, 123 other).  The runner no
longer hides 546 module-flagged tests behind skips, and the 435 extra passes
come mostly from fixture resolution now working.

Targeted suites: `test262_module_fixtures` 6/6, `modules_namespace_conformance`
18/18, `modules` 60/60, `dynamic_import` 13/13 green.
