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
5. **Prototype dispatch** — `StrAt` and `StrConcat` were absent from
   `Builtin::is_proto_method()`, so `String.prototype.at.call(s, i)` and
   `concat.call(s, ...)` fell through to `call_builtin` and returned
   `undefined` instead of invoking the method with the explicit receiver.
   Added both to the proto-method set.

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

`agents/temp/t262-runs/after/test262-string.md` (same harness/corpus/policy,
built from the fixed source with the unique target
`/mnt/e/starail-target-crash31-06-string-t262`):

| result | before | after | delta |
|--------|-------:|------:|------:|
| pass | 521 | 706 | **+185** |
| fail | 619 | 434 | **-185** |
| skip | 83 | 83 | 0 |

Notable per-directory improvements (failures before → after):

| dir | before | after | delta |
|-----|-------:|------:|------:|
| `prototype/trim` | 54 | 7 | -47 |
| `prototype/trimStart` | 18 | 6 | -12 |
| `prototype/trimEnd` | 18 | 6 | -12 |
| `prototype/toLowerCase` | 20 | 12 | -8 |
| `prototype/substring` | 29 | 22 | -7 |
| `prototype/slice` | 21 | 14 | -7 |
| `prototype/indexOf` | 26 | 20 | -6 |
| `prototype/startsWith` | 13 | 7 | -6 |
| `prototype/endsWith` | 11 | 5 | -6 |
| `prototype/toLocaleUpperCase` | 18 | 12 | -6 |
| `prototype/toLocaleLowerCase` | 18 | 12 | -6 |
| `prototype/includes` | 10 | 5 | -5 |
| `prototype/repeat` | 9 | 4 | -5 |
| `prototype/split` | 55 | 39 | -16 |
| `prototype/padStart` / `padEnd` | 7 / 7 | 4 / 4 | -3 / -3 |
| `prototype/at` | 4 | 1 | -3 |
| `prototype/concat` | 13 | 10 | -3 |

Remaining failures are dominated by out-of-scope areas: ES2024
`isWellFormed` / `toWellFormed` (8), RegExp-backed `match` / `replace` /
`search` / `matchAll` (75), legacy Sputnik root cases (40), `String.raw` (15),
Intl locale cases, `$262` realm harness, and Function/Iterator lanes.
