from pathlib import Path
from datetime import datetime, timezone, timedelta
root=Path(r"E:\starail\worktrees\es2022-promise-language")
jst=timezone(timedelta(hours=9))
ts=datetime.now(jst).strftime("%Y/%m/%d/(utc+9)/%H/%M/%S")
agent='[amane-promise](agents/list/amane-promise.md)'

cmdlog=root/'agents/docs/cmdlog.md'
with cmdlog.open('a',encoding='utf-8') as f:
    f.write(f"- [{ts}] {agent} cargo check -p starail-engine (target /mnt/e/starail-target-es2022-promise-language, slot) -> OK\n")
    f.write(f"- [{ts}] {agent} cargo test -p starail-engine --test promise_with_common_fixes -j 1 -> 4 passed, 0 failed\n")
    f.write(f"- [{ts}] {agent} cargo test -p starail-engine --test strict_eval_with -j 1 -> 23 passed, 0 failed\n")
    f.write(f"- [{ts}] {agent} cargo test -p starail-engine --test promise_error_conformance --test promise_es2022_t262 --test promise_rejections --test promise -j 1 -> 30+10+11+16 passed, 0 failed\n")

alog=root/'agents/docs/agents-log.md'
entry=f"""
## {ts} {agent} Promise/with common root-cause fixes (partial)

- Registered amane-promise(v1) on es2022-promise-language@0116944e; initialized memory/profile.
- vm.rs: NewPromiseCapability now throws TypeError for non-constructor receivers (except global Promise Obj) and returns default only for Undefined; Promise.resolve/reject/all/allSettled/any/race now require constructor receiver (TypeError) instead of silent fallback.
- vm.rs: Promise.prototype.then/catch/finally on non-Promise now throw catchable JS TypeError (handled in promise_method) instead of VM Err string.
- vm.rs: promise_species_ctor now reads Symbol.species via real symbol key with string-key fallback.
- vm.rs: with-object binding: var/undeclared assignment walks skip with envs; with_object_for now Result+HasProperty/@@unscopables checks; Load/Store/DeleteVar updated.
- Tests: added `dev/bang-runtime/crates/starail-engine/tests/promise_with_common_fixes.rs` (4 tests). Verified: promise_with_common_fixes 4/0, strict_eval_with 23/0, promise 30/0, promise_error_conformance 10/0, promise_es2022_t262 11/0, promise_rejections 16/0.
- Scope: no modules/eval/class/generator/iteration-env/completion-locality code changes this turn; not ES2022 complete.
"""
with alog.open('a',encoding='utf-8') as f:
    f.write(entry)

cl=root/'CHANGELOG.md'
cl.write_text(cl.read_text(encoding='utf-8').rstrip()+f"\n- {ts} {agent}: Promise capability receiver checks (resolve/reject/combinators throw on non-constructor), Promise.prototype.then/catch/finally catchable TypeError on non-Promise, with @@unscopables and with-env var leak fix; added focused regression tests (4). Verified promise/strict_eval_with suites green.\n", encoding='utf-8')
print('ok')
