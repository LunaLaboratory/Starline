# Test262 Report: LanguageStrict

- date: 2026/11/30/07:47
- engine: starail-engine (`/mnt/e/starail-target-crash31-04-strict-language-t262/debug/examples/run_file`)
- test262: `/home/nekomakura/test262`
- dirs: test/language/directive-prologue test/language/global-code test/language/function-code test/language/identifier-resolution
- timeout per file: 5s
- policy: negative = error expected (phase approx); generated harness prelude (assert/sta/compareArray/propertyHelper/detachArrayBuffer + $262 + assert.throws); skip unsupported includes / module / async

| result | count |
|--------|-------|
| pass | 245 |
| fail | 90 |
| skip | 0 (throws=0 harness=0 flag=0) |

## failure detail

- FAIL `test/language/directive-prologue/10.1.1-32-s.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/directive-prologue/set-accsr-runtime.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError but got a String
- FAIL `test/language/directive-prologue/10.1.1-29-s.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/directive-prologue/10.1.1-31-s.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/directive-prologue/14.1-8-s.js`: bang error: assert failed:
- FAIL `test/language/directive-prologue/get-accsr-not-first-runtime.js`: bang error: 捕捉されなかった例外: ReferenceError: test262unresolvable is not defined
- FAIL `test/language/directive-prologue/10.1.1-30-s.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a SyntaxError but got a ReferenceError
- FAIL `test/language/directive-prologue/set-accsr-not-first-runtime.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError but got a String
- FAIL `test/language/directive-prologue/14.1-14-s.js`: bang error: assert failed:
- FAIL `test/language/directive-prologue/14.1-5-s.js`: bang error: assert failed:
- FAIL `test/language/directive-prologue/14.1-4-s.js`: bang error: assert failed:
- FAIL `test/language/directive-prologue/set-accsr-inside-func-expr-runtime.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError but got a String
- FAIL `test/language/global-code/script-decl-var-err.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/global-code/script-decl-var-collision.js`: bang error: 捕捉されなかった例外: Test262Error: `var` on `let` binding Expected a SyntaxError to be thrown but no exception was thrown at all
- FAIL `test/language/global-code/S10.4.1_A1_T1.js`: bang error: 捕捉されなかった例外: Test262Error: #1: variable x is a property of global object
- FAIL `test/language/global-code/script-decl-func-err-non-extensible.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/global-code/script-decl-func.js`: bang error: assert failed: brandNew should be an own property
- FAIL `test/language/global-code/S10.4.1_A1_T2.js`: bang error: 捕捉されなかった例外: Test262Error: #1: variable x is a property of global object
- FAIL `test/language/global-code/switch-case-decl-strict.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError to be thrown but no exception was thrown at all
- FAIL `test/language/global-code/script-decl-lex-restricted-global.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a SyntaxError to be thrown but no exception was thrown at all
- FAIL `test/language/global-code/decl-var.js`: bang error: assert failed: brandNew should be an own property
- FAIL(negative expected) `test/language/global-code/decl-lex-restricted-global.js`
- FAIL `test/language/global-code/script-decl-lex-lex.js`: bang error: 捕捉されなかった例外: Test262Error: `let` binding Expected a SyntaxError to be thrown but no exception was thrown at all
- FAIL `test/language/global-code/script-decl-func-err-non-configurable.js`: bang error: 捕捉されなかった例外: Test262Error: writable, non-enumerable data property Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/global-code/switch-dflt-decl-strict.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError to be thrown but no exception was thrown at all
- FAIL `test/language/global-code/decl-func.js`: bang error: assert failed: brandNew should be an own property
- FAIL `test/language/global-code/script-decl-lex-var.js`: bang error: 捕捉されなかった例外: Test262Error: variable Expected a SyntaxError to be thrown but no exception was thrown at all
- FAIL `test/language/global-code/script-decl-lex.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/language/global-code/script-decl-var.js`: bang error: assert failed: brandNew should be an own property
- FAIL `test/language/global-code/decl-lex-configurable-global.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'configurable')
- FAIL `test/language/global-code/decl-lex.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/language/global-code/block-decl-strict.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError to be thrown but no exception was thrown at all
- FAIL `test/language/function-code/10.4.3-1-16gs.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/function-code/10.4.3-1-34-s.js`: bang error: assert.sameValue failed: object !== undefined (f())
- FAIL `test/language/function-code/10.4.3-1-28gs.js`: bang error: 捕捉されなかった例外: 'this' had incorrect value!
- FAIL `test/language/function-code/10.4.3-1-14gs.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/function-code/block-decl-onlystrict.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'constructor')
- FAIL `test/language/function-code/10.4.3-1-13-s.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/function-code/10.4.3-1-9gs.js`: bang error: 捕捉されなかった例外: 'this' had incorrect value!
- FAIL `test/language/function-code/S10.2.1_A5.2_T1.js`: bang error: assert.sameValue failed: undefined !== number ()
- FAIL `test/language/function-code/10.4.3-1-35gs.js`: bang error: 捕捉されなかった例外: 'this' had incorrect value!
- FAIL `test/language/function-code/10.4.3-1-1-s.js`: bang error: assert.sameValue failed: number !== object (bar.call(1))
- FAIL `test/language/function-code/10.4.3-1-83-s.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/function-code/10.4.3-1-35-s.js`: bang error: assert.sameValue failed: object !== undefined ()
- FAIL `test/language/function-code/10.4.3-1-15gs.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/function-code/10.4.3-1-29-s.js`: bang error: assert failed: f1() !== true
- FAIL `test/language/function-code/10.4.3-1-83gs.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/function-code/10.4.3-1-7-s.js`: bang error: assert.sameValue failed: object !== undefined (f())
- FAIL `test/language/function-code/10.4.3-1-64-s.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/function-code/10.4.3-1-32-s.js`: bang error: assert failed: f1() !== true
- FAIL `test/language/function-code/10.4.3-1-65-s.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/function-code/10.4.3-1-27-s.js`: bang error: assert failed: f1() !== true
- FAIL `test/language/function-code/10.4.3-1-2-s.js`: bang error: assert.sameValue failed: string !== object (bar.call("1"))
- FAIL `test/language/function-code/10.4.3-1-16-s.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/function-code/10.4.3-1-103.js`: bang error: プロパティアクセス不可: Number(5.0)
- FAIL `test/language/function-code/10.4.3-1-11gs.js`: bang error: 捕捉されなかった例外: 'this' had incorrect value!
- FAIL `test/language/function-code/10.4.3-1-34gs.js`: bang error: 捕捉されなかった例外: 'this' had incorrect value!
- FAIL `test/language/function-code/10.4.3-1-65gs.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/function-code/10.4.3-1-30gs.js`: bang error: 捕捉されなかった例外: 'this' had incorrect value!
- FAIL `test/language/function-code/10.4.3-1-7gs.js`: bang error: 捕捉されなかった例外: 'this' had incorrect value!
- FAIL `test/language/function-code/10.4.3-1-104.js`: bang error: プロパティアクセス不可: Number(5.0)
- FAIL `test/language/function-code/10.4.3-1-64gs.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/function-code/10.4.3-1-84-s.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/function-code/10.4.3-1-4-s.js`: bang error: assert.sameValue failed: boolean !== object (bar.call(true))
- FAIL `test/language/function-code/10.4.3-1-29gs.js`: bang error: 捕捉されなかった例外: 'this' had incorrect value!
- FAIL `test/language/function-code/10.4.3-1-27gs.js`: bang error: 捕捉されなかった例外: 'this' had incorrect value!
- FAIL `test/language/function-code/10.4.3-1-33-s.js`: bang error: assert.sameValue failed: object !== undefined (f())
- FAIL `test/language/function-code/10.4.3-1-32gs.js`: bang error: 捕捉されなかった例外: 'this' had incorrect value!
- FAIL `test/language/function-code/10.4.3-1-33gs.js`: bang error: 捕捉されなかった例外: 'this' had incorrect value!
- FAIL `test/language/function-code/10.4.3-1-30-s.js`: bang error: assert failed: f1() !== true
- FAIL `test/language/function-code/10.4.3-1-31-s.js`: bang error: assert failed: f1() !== true
- FAIL `test/language/function-code/switch-case-decl-onlystrict.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'constructor')
- FAIL `test/language/function-code/S10.2.1_A4_T2.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'constructor')
- FAIL `test/language/function-code/S10.4.3_A1.js`: bang error: 捕捉されなかった例外: Test262Error: #1: "this" leaked as: [object Object]
- FAIL `test/language/function-code/10.4.3-1-14-s.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/function-code/10.4.3-1-106.js`: bang error: プロパティアクセス不可: Number(5.0)
- FAIL `test/language/function-code/10.4.3-1-17-s.js`: bang error: assert.sameValue failed: object !== undefined (eval("typeof this"))
- FAIL `test/language/function-code/10.4.3-1-28-s.js`: bang error: assert failed: f1() !== true
- FAIL `test/language/function-code/10.4.3-1-11-s.js`: bang error: assert.sameValue failed: object !== undefined ()
- FAIL `test/language/function-code/10.4.3-1-9-s.js`: bang error: assert.sameValue failed: object !== undefined (f())
- FAIL `test/language/function-code/10.4.3-1-31gs.js`: bang error: 捕捉されなかった例外: 'this' had incorrect value!
- FAIL `test/language/function-code/10.4.3-1-84gs.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/function-code/10.4.3-1-13gs.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/function-code/S10.2.1_A4_T1.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'prototype')
- FAIL `test/language/function-code/switch-dflt-decl-onlystrict.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'constructor')
- FAIL `test/language/function-code/10.4.3-1-105.js`: bang error: プロパティアクセス不可: Number(5.0)
- FAIL `test/language/function-code/10.4.3-1-15-s.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/identifier-resolution/S10.2.2_A1_T3.js`: bang error: 捕捉されなかった例外: Test262Error: #1: Scope chain disturbed
- FAIL(negative expected) `test/language/identifier-resolution/assign-to-global-undefined.js`
- FAIL `test/language/identifier-resolution/S11.1.2_A1_T1.js`: bang error: 数値変換できません: Undefined
