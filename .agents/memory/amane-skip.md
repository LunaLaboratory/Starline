# memory: amane-skip

所有者専用。他者は読まないこと。

## 2026/11/30/(utc)/20/37/26

Session scope: Test262 skip reduction and runner false-failure fixes in E:/starail/worktrees/es2022-skip-harness, branch es2022-skip-harness, base integration-round2 0116944e. Use mandated cargo/test262 slots and /mnt/e/starail-target-es2022-skip-harness. No push, no engine-semantic fakery, no ES2022 claim.

## 2026/12/01/(utc)/00/45/00

Resumed from uncommitted v2 work. State:
- Rust v2 implemented in test262_harness.rs / test262_manifest.rs / capi.rs / run_file.rs; explicit v1 replay kept. Unit tests 31/31 green after fixing stale preserves_strict_directive assertion.
- Integration tests were failing because they asserted engine gaps (strict assignment throws, real detach, native function source, UShr helper). Rewrote to assert only runner guarantees. decimalToHexString.js and nativeFunctionMatcher.js dropped from enabled helpers (vendored + documented blockers). Full integration rerun was still QUEUED on the shared cargo lock (another agent's es2022-coverage run held it) at last check -- verify it is green before reporting.
- Shell: test262-common.sh + test262-modules.sh updated (CR/multiline/fixtures/explicit policy). New scripts/test262-common.test.sh passes 17/17 when run directly.
- New docs/test262-skip-v2.md has v1 baseline; v2 hash and before/after counts still marked PENDING_GENERATION. Need to generate candidate manifest with examples/t262_manifest using policy starail-test262-prelude-v2-candidate into test262-es2022-manifest-v2-candidate.json (never overwrite frozen v1), compute SHA-256, fill doc, then run dev/bang-runtime/tests/test262_skip_policy_test.py.
- Frozen v1 SHA-256: F2CF3112654E1953761C5E33667BD612D10BBB4F324683F5D39F8E7935269E9E; entries 47463 / skips 17560 / runnable 29903 / fixtures 294.
- Must commit with CHANGELOG + append-only logs. Do not claim ES2022.

