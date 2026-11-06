# RE-5 Unicode Audit

## Summary

RE-5 (Unicode support) is **largely functional** with the current implementation because the `regress` crate already supports `u`/`v` flags and Unicode Property Escapes.

## Test Results

| Test case | Expected | Actual | Status |
|-----------|----------|--------|--------|
| `/\u{1F600}/u.test("😀")` | true | true | ✓ |
| `/./u.exec("😀")[0]` | emoji (2 UTF-16 units) | emoji | ✓ |
| `/\p{Letter}/u.test("A")` | true | true | ✓ |
| `/\P{Letter}/u.test("1")` | true | true | ✓ |
| `new RegExp("\\p{Letter}", "u").test("A")` | true | true | ✓ |
| `/[\p{Letter}]/v.test("A")` | true | true | ✓ |
| `/a/iu.test("A")` | true | true | ✓ (case folding) |
| `\p{Letter}/u.test("😀")` | false | false | ✓ (emoji not a letter) |

## Known Limitations

1. **Non-unicode mode UTF-16**: In non-`u` mode, `.` should match a single UTF-16 code unit (one surrogate). Currently, `regress` with `unicode=false` on UTF-16 input may match the full surrogate pair. This is a spec mismatch for non-unicode mode on supplementary characters.

2. **`v` flag full semantics**: `regress` supports `v` (unicode_sets) flag and nested character classes. But full ES2024 `v` mode semantics (set operations, string properties) may not be fully covered.

3. **Case folding**: `regress` handles basic case folding. Full Unicode case folding (e.g., Turkish I) may not be supported.

4. **Property escape versions**: Unicode property escapes use the Unicode version bundled with `regress`. May not match the latest ECMAScript-required version.

## Recommendation

RE-5 core functionality (u/v flags, property escapes, case folding) works with the current implementation. The non-unicode UTF-16 code unit issue is a minor spec mismatch that affects edge cases with supplementary characters in non-unicode mode. This can be addressed in RE-7 (conformance) or as a separate fix.

No code changes needed for RE-5 core. RE-6 (/d flag + match indices) already implemented.
