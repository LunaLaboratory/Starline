# memory: aozora

所有者専用。他者は読まないこと。

## 2026/11/30/(utc)/01/26/01

array-conformance2 owner. Base 392f7f30, branch array-conformance2, E: worktree.

## 2026/11/30/(utc)/01/57/06

Turn1 complete. Key decisions: arrays use Array.prototype as proto root (no per-instance proto storage); species via internal string key 'Symbol(Symbol.species)' on functions; GC must root exception/last_uncaught; new honors explicit Arr/Func returns. Known gaps: live Get during callback iteration (snapshot), Object.create absent.

