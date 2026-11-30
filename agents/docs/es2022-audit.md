# ES2022 Feature Audit — integrated re-evaluation

- Date: 2026/11/30
- Branch: `integration-round2`
- Runtime source: `d8852899`（full regression fixes; later commits are report/bookkeeping only）
- Auditor: [amane](agents/list/amane.md)(v1) with two read-only subagent audits
- Verdict: **ES2022 not achieved**

## 1. Verification snapshot

| Check | Result |
|---|---|
| Full Cargo regression | **0 failed**（1,283 passed / 70 test-result entries; separate harness run を含む。lib 449/449、harness 12/12） |
| Fresh Test262 execution | 全23 category 完了 |
| Corpus | `2a1ade303f72d3de80565c921d685222405c32ce` |
| Frozen manifest hash | `f2cf3112654e1953761c5e33667bd612d10bbb4f324683f5d39f8e7935269e9e` |
| Raw core11 | 5,434 pass / 3,832 fail / 2,784 skip |
| Raw additional categories | 4,720 pass / 3,063 fail / 649 skip |
| ES2022 in-scope evaluated union | 9,562 pass / 5,682 fail / 2,333 skip / 17,577 total |
| pass/total | **54.40%**（95% gate 未達） |
| skip rate | **13.27%**（5% gate 未達） |
| Manifest coverage | **37.03%**（17,577 / 47,463; 29,886件未評価） |

Reports:

- `dev/bang-runtime/reports/reeval-integrated-20261130/test262-summary.md`
- `dev/bang-runtime/reports/reeval-integrated-20261130/test262-scope-audit.md`
- `dev/bang-runtime/reports/reeval-integrated-20261130/test262-failure-triage.md`

## 2. Feature evidence audit

Every ES2022-specific feature named in the checklist now has targeted Rust evidence, but this is **not Test262 certification**.

| Feature | Current status | Evidence |
|---|---|---|
| Class static blocks / public/private/static fields | Implemented + targeted tests | `tests/class_private_elements.rs`, `tests/function_class_conformance.rs` |
| Top-level await | Implemented + targeted tests | `tests/modules.rs:642-659`, `tests/modules_namespace_conformance.rs:203-229` |
| `Array.prototype.at` / `Object.hasOwn` | Implemented + targeted tests | `tests/object_reflect_conformance.rs`, `tests/array_conformance_remaining.rs` |
| RegExp `d` flag / indices | Implemented + targeted tests | `tests/regexp_conformance.rs:136-159`, `tests/regexp_engine_deep.rs:177-186` |
| Error cause / AggregateError | Implemented + targeted tests | `tests/error_cause_desc.rs:12-22,94-105` |
| Strict mode / sloppy `with` | Implemented + targeted tests | `tests/strict_language.rs`, `tests/strict_eval_with.rs` |
| Map/Set/WeakMap/WeakSet | Implemented + targeted tests | `tests/map_set.rs`, `tests/collection_es2022_conformance.rs` |
| Proxy/Reflect | Implemented + targeted tests | `tests/proxy_reflect_es2022.rs` |
| BigInt | Implemented + targeted tests | `tests/bigint_conformance.rs` |
| Function bind/default/rest/arguments | Implemented + targeted tests | `tests/function_prototype.rs`, `tests/function_class_conformance.rs` |
| Generator throw/return/custom iterator/yield* | Implemented + targeted tests | `tests/generator_async_conformance.rs`, `tests/iterator_conformance.rs` |
| JSON replacer/space/reviver | Implemented + targeted tests | `tests/json_full_conformance.rs` |
| Atomics/SAB | Partial; documented deviations A–F/I | `docs/atomics-deviations.md` |

`ES2022.md` の旧い「未実装」表示（strict、with、class、TLA、Map/Set、Proxy/Reflect、BigInt、bind 等）は更新済み。`findLast` は ES2023+、`waitAsync` と growable SAB は ES2022 外の拡張として扱う。

## 3. Runner / policy blockers

1. **Negative validation is approximate in the fresh run.**
   - `T262_STRICT_NEGATIVE` は未設定。
   - 実行された negative test 889件のうち、884件は phase/error-class を検証せずに pass。
   - strict negative の再実行が必要。

2. **Strict-mode harness handling is incorrect.**
   - runnable な `"use strict"` 5件で prelude 挿入により directive がずれる。
   - runnable な `onlyStrict` 599件に strict injection がない。
   - multiline `flags:` 155件を shell regex が認識しない。現 categories 外のため latent。

3. **Fixture handling is nonstandard.**
   - 現在の runner は `*_FIXTURE.js` を standalone test として実行している。
   - ES2022 in-scope union の fail には fixture failure 55件が含まれる。
   - Modules runner artifact は22件。これらを engine failure と混同しない。

4. **CR-only frontmatter skip mismatch 1件。**
   - `test/built-ins/Function/prototype/toString/line-terminator-normalisation-CR.js`
   - shell の `awk` が frontmatter を取得できず、unsupported include の skip 判定が漏れた。
   - `assertToStringOrNativeFunction is not defined` は runner-attributable false failure。

5. **Manifest coverage is incomplete.**
   - 今回の23カテゴリは frozen ES2022 in-scope 47,463件の37.03%のみ。
   - 残り29,886件は未評価。カテゴリ外の結果を gate に含めない。

## 4. Residual failure concentration

ES2022 in-scope failure の多いカテゴリ:

- Object: 1,219
- Array: 1,258
- RegExp: 518
- String: 332
- TypedArray ecosystem: 321
- Date: 324
- LanguageEval: 219
- Promise: 175
- Collection: 153

詳細な error signature と path prefix は `test262-failure-triage.md` を参照。triage は heuristic であり、runner artifact を勝手に差し引かない。

## 5. Gate decision

| Gate | Status |
|---|---|
| Full Cargo 0 failed | PASS |
| Frozen corpus/manifest/policy 一致 | PASS |
| ES2022 pass/total >= 95% | BLOCKED（54.40%） |
| Skip rate <= 5% | BLOCKED（13.27%） |
| Strict negative phase/error-class | BLOCKED |
| Runner-attributable failure zero | BLOCKED |
| Full manifest coverage | BLOCKED（37.03%） |
| Final audit approval | BLOCKED |

**ES2022 is not claimed.**
