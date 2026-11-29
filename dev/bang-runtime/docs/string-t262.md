# crash31-06: String Test262 ES2022 classification

- base: `crash30/16-string-utf16` @ `9a179c62`
- runner: `dev/bang-runtime/scripts/test262-string.sh` (`test/built-ins/String`)
- corpus: `/home/nekomakura/test262`, timeout 10s/file
- policy: generated harness prelude (`assert.js` / `sta.js` / `compareArray.js` /
  `propertyHelper.js` / `detachArrayBuffer.js` + `$262` + `assert.throws`);
  unknown includes skipped (83), `module` / `async` skipped.
- ES2024 `isWellFormed` / `toWellFormed` are explicitly out of scope.

## Baseline (before changes, base-commit `run_file`)

`agents/temp/t262-runs/baseline/test262-string.md` (regenerable, not committed):

| result | count |
|--------|-------|
| pass | 521 |
| fail | 619 |
| skip | 83 |

### Failure distribution by directory (top)

| dir | fails |
|-----|------:|
| `prototype/split` | 55 |
| `prototype/trim` | 54 |
| `String` (root / legacy) | 40 |
| `prototype/substring` | 29 |
| `prototype/match` | 29 |
| `prototype/indexOf` | 26 |
| `prototype/replaceAll` | 23 |
| `prototype/slice` | 21 |
| `prototype/replace` | 21 |
| `prototype/toLowerCase` | 20 |
| `prototype/search` | 19 |
| `prototype/trimStart` / `trimEnd` | 18 / 18 |
| `prototype/toLocaleUpperCase` / `toLocaleLowerCase` | 18 / 18 |
| `prototype/lastIndexOf` | 17 |
| `String/raw` | 15 |
| `prototype/startsWith` / `endsWith` / `concat` | 13 / 11 / 13 |
| `prototype/normalize` | 11 |
| `prototype/matchAll` / `includes` | 11 / 10 |
| `prototype/repeat` / `localeCompare` / `padStart` / `padEnd` | 9 / 8 / 7 / 7 |
| `prototype/at` / `codePointAt` | 4 / 4 |

## ES2022 in-scope classifications

1. **Receiver coercion** — `RequireObjectCoercible` + `ToString(this)`.
   `slice` / `substring` / `substr` / `indexOf` / `includes` / `lastIndexOf` /
   `at` / `startsWith` / `endsWith` / `padStart` / `padEnd` / `repeat` /
   `trim*` / `concat` / `split` / `match*` / `replace*` / `search` / `normalize` /
   `localeCompare` / `toUpperCase` / `toLowerCase` previously used helpers that
   returned `""` for any non-string receiver instead of throwing
   (`null`/`undefined`/`Symbol`) or coercing (`number`, `object` with `toString`).
   Fixed by routing all through `string_recv_units()`.
2. **UTF-16 code units** — `at`, `startsWith`, `endsWith`, `padStart`, `padEnd`,
   `repeat`, `trim*` and `split` previously counted Unicode scalar values
   (`chars()`) rather than UTF-16 code units. Fixed with `Vec<u16>` paths that
   preserve lone surrogates.
3. **Argument coercion** — position/index arguments used `to_number()` which
   ignores objects and never throws for `Symbol` / `BigInt`. Fixed with
   `js_to_number()` / `to_integer_or_infinity_arg()`.
   `split` limit now uses `ToUint32` (spec order: before separator `ToString`).
4. **Descriptors** — `String.fromCharCode.length` was 3 (spec: 1) and
   `String.prototype.padStart/padEnd.length` were 2 (spec: 1).
   Verified against Node 24 runtime values.

## Out of scope / classified as not-fixable here

- ES2024: `isWellFormed` (4) and `toWellFormed` (4) failures — intentionally excluded.
- Locale-sensitive: `toLocaleUpperCase` (18), `toLocaleLowerCase` (18),
  `localeCompare` (8) — require ECMA-402 locale data (Intl lane).
- Harness/realm: `proto-from-ctor-realm` (`$262`), 3 unsupported-syntax cases,
  `ReferenceError: Function is not defined` (Function/Class lane), and legacy
  Sputnik tests relying on `with` statements / writable string indices.
- String iterator (`Symbol.iterator`, 4) belongs to the Iterator-protocol lane.
- Full RegExp-backed `match` / `replace` semantics remain partial (RegExp lane);
  this change only fixes receiver coercion at the String boundary.

## After-run delta

(filled in after the fixed build + Test262 rerun)
