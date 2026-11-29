# Starail Test262 category summary

- generated: 2026/11/29/(utc+9)/19/05/30
- engine: starail-engine (`run_file --test262`), WSL native build
- test262: `~/test262`
- policy: negative = error expected (phase approx); harness assert.js/sta.js builtin; skip assert.throws / module / async; timeout 10s/file

| category | test262 dirs | pass | fail | skip | pass rate |
|----------|--------------|------|------|------|-----------|
| Symbol | `test/built-ins/Symbol` | 10 | 32 | 56 | 23.8% |
| Reflect | `test/built-ins/Reflect` | 9 | 32 | 112 | 22.0% |
| BigInt | `test/built-ins/BigInt` | 6 | 24 | 47 | 20.0% |
| Proxy | `test/built-ins/Proxy` | 71 | 56 | 184 | 55.9% |
| Modules | `test/language/module-code` | 50 | 107 | 598 | 31.8% |
| Iterator | `test/built-ins/Iterator` | 0 | 244 | 440 | 0.0% |
| Promise | `test/built-ins/Promise` | 14 | 142 | 576 | 9.0% |
| RegExp | `test/built-ins/RegExp` | 408 | 449 | 1022 | 47.6% |
| String | `test/built-ins/String` | 315 | 568 | 340 | 35.7% |
| TypedArray | `TypedArray + ArrayBuffer/DataView/SAB/Atomics` | 102 | 169 | 2456 | 37.6% |
| Object | `test/built-ins/Object` | 447 | 1659 | 1305 | 21.2% |
| **total** | | **1432** | **3482** | **7136** | **29.1%** |
