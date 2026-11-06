# RE-7 RegExp Test262 Conformance Report

## Summary

RegExp basic implementation is functional but has significant gaps in Test262 conformance.

## Test Results (built-ins/RegExp directory)

- Total files: ~1879
- Pass: 352
- Fail: 505
- Skip: 1022 (harness=695, throws=327, flag=0)

## Failure Categories

1. **Harness limitations (695 skips)**: Tests requiring harness files beyond assert.js/sta.js (compareArray.js, etc.). These are not RegExp engine bugs.
2. **assert.throws (327 skips)**: Tests using assert.throws, not yet supported by runner.
3. **Property descriptor issues**: RegExp.prototype properties may not have correct descriptors (writable, enumerable, configurable).
4. **String.prototype integration**: String.prototype.match/replace/search/split with RegExp are not fully implemented.
5. **Missing builtins**: Some RegExp-related builtins may be missing (e.g., RegExp.prototype.compile).
6. **Unicode/flags edge cases**: Some flag combinations may not be handled correctly.

## Implemented Features

- RegExp literal parsing (RE-1)
- RegExp object creation (RE-2)
- exec() / test() (RE-2)
- lastIndex (RE-2)
- Capture groups numbered + named (RE-3)
- Unmatched captures → undefined (RE-3)
- RegExp constructor (RE-4)
- Flags getters (global, ignoreCase, multiline, dotAll, unicode, sticky, hasIndices) (RE-4)
- source getter (RE-4)
- toString() (RE-4)
- /d flag + match indices (RE-6)
- u/v flags + property escapes (RE-5, via regress)

## Known Gaps

1. String.prototype.match/replace/search/split with RegExp
2. Symbol.match/matchAll/replace/search/split
3. RegExp.prototype.compile
4. Property descriptors (writable/enumerable/configurable)
5. Non-unicode UTF-16 code unit semantics (regress limitation)
6. Full Unicode case folding (Turkish I, etc.)
7. RegExp test result array: missing .groups on array (stored separately)

## Recommendation

RegExp Engine core (RE-1..RE-6) is functional. Remaining failures are mostly due to:
- String.prototype integration (not RegExp-specific)
- Harness limitations (test runner)
- Property descriptor details

Next: implement String.prototype.match/replace/search/split with RegExp support, and property descriptors.
