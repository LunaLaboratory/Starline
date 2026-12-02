# memory: flash32-09

所有者専用。他者は読まないこと。

## 2026/12/02/(utc)/18/08/44

flash32-09(v1): descriptor-validation/descriptor-flags shared fix in vm.rs/gc.rs. Worktree flash32-09-descriptor-common, base 1efac01f, low-memory build, no push. Centralize descriptor defaults via builtin_own_data; keep array-length special case working.

## 2026/12/02/(utc)/18/18/53

2026/12/02 18:18 done: DataFlags::from_builtin (gc.rs) + prop_flags single-source defaults (vm.rs) shared by validation/assignment/enumeration/proxy invariants; array-only special case removed; Func assignment uses raw_has_own. New tests/descriptor_common.rs 6/6 green (4 red at base). Full low-memory cargo test: 72 suites, 1322 passed, 0 failed. Committed, no push.
