# Test262 skip reduction — v2 candidate policy

Author: `amane-skip` (see `agents/list/amane-skip.md`). Candidate only: this does
**not** claim ES2022 conformance and does not change engine semantics. All
changes are in the runner/harness layer; the frozen v1 manifest is preserved
byte-for-byte.

## Frozen v1 baseline (read-only)

Artifact: `dev/bang-runtime/test262-es2022-manifest.json`

| field | value |
|---|---|
| schema_version | 1 |
| harness_policy | `starail-test262-prelude-v1` |
| corpus | `/mnt/d/test262` |
| corpus_commit | `2a1ade303f72d3de80565c921d685222405c32ce` |
| SHA-256 | `F2CF3112654E1953761C5E33667BD612D10BBB4F324683F5D39F8E7935269E9E` |
| entries | 47463 |
| manifest skips | 17560 |
| manifest runnable | 29903 |
| excluded_post_es2022 | 6632 |
| `*_FIXTURE.js` still counted as entries | 294 |

Frozen-v1 skip reasons, grouped (one `skip_reasons` row may combine reasons):

| reason group | rows |
|---|---|
| `harness:unsupported-include:*` | 5355 |
| `flag:async` | 4923 (plus 48/22 combined with `module`) |
| `flag:module` | 580 (plus combined rows above) |
| feature gates (Temporal / Intl / post-ES2022 / proposals) | remainder (~6600) |

Most frequent unsupported includes among skipped rows:

| include | rows |
|---|---|
| `testTypedArray.js` | 1761 |
| `temporalHelpers.js` | 1606 |
| `isConstructor.js` | 530 |
| `regExpUtils.js` | 453 |
| `testIntl.js` | 94 |
| `asyncHelpers.js` (plus async flag) | 93 |
| `fnGlobalObject.js` | 90 |
| `decimalToHexString.js` | 82 |
| `nativeFunctionMatcher.js` | 69 |
| `atomicsHelper.js` | 59 |
| `deepEqual.js` | 46 |

`entry_flags`: generated 16584, async 5157, noStrict 2631, module 670,
onlyStrict 665 (of which 599 were runnable in the integrated audit and received
no strict injection under v1).

## Runner/harness fixes (explicit, reproducible)

1. **Directive prologue ordering.** `preprocess` detects the leading directive
   prologue (skipping comments/frontmatter) and emits the original directive
   verbatim *before* the generated prelude. v1 replaced it with a canonical
   `"use strict";` and could displace it. The directive is never duplicated.
2. **`onlyStrict`.** Injects `"use strict";` before the prelude only when
   `noStrict` is absent. Multiline and CR-only flag lists are parsed. Whether
   strict-mode *assignments* throw is an engine gap, not asserted here.
3. **Multiline `flags:`.** `list_values` handles inline `[a, b]`, indented YAML
   lists, quoting and dedup for both includes and flags (Rust + awk).
4. **CR-only frontmatter.** Normalized to LF before parsing (Rust
   `normalized_frontmatter`, shell `tr '\r' '\n'`). This removes the
   runner/spec skip mismatch.
5. **Fixture exclusion.** `*_FIXTURE.js` is a support file, never a standalone
   test. Both shell runners use `t262_is_fixture`; the v2 manifest records
   `excluded_fixtures`.
6. **Explicit versioning.** `preprocess_v1`, `includes_v1`,
   `is_supported_include_v1`, `parse_frontmatter_v1` and `--test262-v1` /
   `--test262-module-v1` reproduce the frozen policy. `T262_HARNESS_POLICY`
   selects v1 replay or the v2 candidate; the default is v2 candidate.
7. **Vendored helpers.** Ten upstream helpers are embedded byte-for-byte from
   corpus `2a1ade3` with BSD `LICENSE` and per-file SHA-256 in
   `crates/starail-engine/test262-harness/README.md`. They are assertions/data,
   not engine implementations. `isConstructor.js` keeps its existing compact
   equivalent.

## v2 candidate policy and artifacts

- Policy id: `starail-test262-prelude-v2-candidate` (schema 2; adds
  `excluded_fixtures`).
- Candidate manifest: `dev/bang-runtime/test262-es2022-manifest-v2-candidate.json`
  (never written over the frozen v1 file).
- Frozen v1 SHA-256: `F2CF3112654E1953761C5E33667BD612D10BBB4F324683F5D39F8E7935269E9E`.
- Candidate SHA-256: 22FB86D48EE55BAB602B61D8DA4CFE9B527D4BF6946099707F999F1DEC32DB29.
- Before/after:

| metric | v1 frozen | v2 candidate | delta |
|---|---:|---:|---:|
| entries | 47463 | 47169 | -294 (fixtures excluded) |
| skip rows | 17560 | 14533 | -3027 |
| runnable | 29903 | 32636 | +2733 |
| excluded_fixtures | n/a | 294 | +294 |

The runnable delta is +2733 because 294 fixture files moved out of entries
into excluded_fixtures; skip rows decreased by 3027. Net newly runnable tests
are 2733 relative to v1 runnable, and 3027 fewer skip rows.

## Blockers deliberately NOT worked around

- Strict-mode assignment enforcement is missing in the engine; tests assert
  only directive placement/injection, not strict semantics.
- `$262.detachArrayBuffer` only sets a `\0detached` marker; `byteLength` does
  not become 0. The v2 prelude exposes the upstream `$DETACHBUFFER` name but
  does not fake detach semantics.
- `decimalToHexString.js` uses `>>>=`, which reaches the unhandled `UShr` arm in
  `Vm::apply_bin`; vendored but not embedded.
- `nativeFunctionMatcher.js` needs `[native code]` function source text;
  vendored but not embedded.
- `async` (4923) and `module` (580) flags remain runner skips; module tests are
  handled by a separate module-aware runner.
- `temporalHelpers.js` (1606), `testIntl.js` (94), `atomicsHelper.js` (59),
  `promiseHelper.js`, `sm/*-shell.js` and Temporal/Intl/post-ES2022 feature
  gates require host or proposal semantics that must not be faked.

## Reproduction

Cargo commands use `CARGO_TARGET_DIR=/mnt/e/starail-target-es2022-skip-harness`,
low-memory env, `-j 1`, and the mandated
`crash30_cargo_slot.sh`; Test262 runs use `es2022_verify_slot.sh`.

```
cargo test -j 1 --manifest-path .../crates/starail-engine/Cargo.toml \
  --lib test262_ --test test262_harness
bash scripts/test262-common.test.sh
cargo run -j 1 --example t262_manifest -- /mnt/d/test262 \
  dev/bang-runtime/test262-es2022-manifest-v2-candidate.json \
  2a1ade303f72d3de80565c921d685222405c32ce \
  starail-test262-prelude-v2-candidate
```
