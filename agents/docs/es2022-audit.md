# ES2022 Feature Audit (Agent D)

Date: 2026/11/02. Branch: fix/function-hoisting. Scope: docs only.

## 1. Feature status

| Feature | Status | Evidence |
|---|---|---|
| Top-level await | Unimplemented | No `await`/`async` keywords in parser/ast/vm/compiler. ES2022.md marks async/await `[ ]`. |
| Private elements (#x) | Implemented | vm.rs: PrivateNameNew, PrivateGet/Set/In, RegisterPrivate* ops; compiler.rs PrivateMember/PrivateIn; f8750524 fixed brand check (#x in obj) TypeError on non-object. |
| Static blocks | Implemented | vm.rs RunStaticBlock op; compiler.rs line ~2845 "static block: this=C で inline 実行". |
| Error Cause | Implemented | vm.rs make_error path reads options.cause and sets e.cause (commit 3cd43ad5). Test es2022_builtins_at_hasown_errorcause passes. |
| RegExp match indices (d flag) | Unimplemented | RegExp engine not implemented (Agent D prior report). |
| Strict mode | Unimplemented | ES2022.md marks `[ ]`. |
| Classes (class/extends/super/private) | Partially implemented | Private elements done; class syntax itself partially (ES2022.md `[ ]` class). |

## 2. Test262 result (current)

- pass: 1132
- fail: 103
- skip: 485 (throws=380, harness=103, flag=2)

## 3. Failure classification (103 failures)

### By category

| Category | Count | Notes |
|---|---:|---|
| Unimplemented feature (builtins) | 32 | TypedArray 18, Map/Set 10, Proxy 1, parseInt 1, using declarations 1, with statement 5, labeled break/continue 4 (mixed). |
| Spec mismatch (lexical scope) | 7 | block scope open/close inside/outside. |
| Runtime bug | 16 | iterator methods 4, Symbol.iterator 4, stack underflow 2, enumeration 1, plus other completion/arguments/generator/iterator close/string iteration. |
| Test harness / negative-scope | 5 | negative expected scope-lex async/gen/class. |
| Other (completion values, control flow, etc.) | 43 | scattered spec edge cases. |

### By feature cause (approximate, overlap allowed)

| Cause | Count |
|---|---:|
| TypedArray/Map/Set/Proxy builtins (unimplemented) | 29 |
| Strict mode | 0 (strict mode tests not in this suite) |
| Top-level await | 0 (async tests skipped via flag) |
| Private elements | 0 (no private-element failures in this suite) |
| RegExp | 0 (no RegExp tests in this suite) |
| Labeled break/continue | 2 |
| Block lexical scope | 7 |
| Iterator/Generator runtime bugs | ~12 |
| With statement (unimplemented) | 5 |

## 4. Notes

- The selected Test262 directories do not include RegExp, async/await, module, or class test paths, so failures there are not represented in the 103 count.
- Top-level await, RegExp match indices, and strict mode remain entirely unimplemented and are the next major milestones.
- Private elements, static blocks, and Error Cause are verified implemented and passing their targeted tests.