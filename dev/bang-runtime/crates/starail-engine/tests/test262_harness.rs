//! Runner-level tests for the Test262 harness prelude and `$262` host object.
//!
//! These exercise the same entry point the shell runner uses
//! (`capi::run_source_test262`), not internal VM helpers, so they also guard
//! the harness preprocessing step itself.

use starail_engine::capi::run_source_test262;

fn ok(src: &str) {
    if let Err(e) = run_source_test262(src) {
        panic!("expected success, got error: {e}");
    }
}

fn fails(src: &str) {
    if run_source_test262(src).is_ok() {
        panic!("expected failure, source succeeded");
    }
}

#[test]
fn core_assert_api_still_works() {
    ok("assert(true, 'ok'); assert.sameValue(1, 1); assert.notSameValue(1, 2);");
    fails("assert.sameValue(1, 2);");
    fails("assert.notSameValue(1, 1);");
}

#[test]
fn assert_throws_checks_error_name_and_missing_throw() {
    ok("assert.throws(TypeError, function () { null.x; });");
    ok("assert.throws(RangeError, function () { throw new RangeError('r'); });");
    fails("assert.throws(TypeError, function () { throw new RangeError('r'); });");
    fails("assert.throws(TypeError, function () { return 1; });");
    // Non-function second argument is rejected by the harness.
    fails("assert.throws(TypeError, 1);");
}

#[test]
fn assert_throws_handles_test262_error_string() {
    ok("assert.throws(Test262Error, function () { throw new Test262Error('boom'); });");
    // Harness-originated failures are Test262Error strings too and remain
    // catchable by an outer assert.throws.
    ok("assert.throws(Test262Error, function () { \
           assert.throws(TypeError, function () { throw new RangeError('x'); }); \
       });");
}

#[test]
fn assert_throws_returns_caught_value() {
    ok("var e = assert.throws(TypeError, function () { null.x; }); assert.sameValue(e.name, 'TypeError');");
}

#[test]
fn compare_array_supports_arrays_and_array_likes() {
    ok("assert.compareArray([1, 2, 3], [1, 2, 3]);");
    ok("assert(compareArray([1, 2], [1, 2]));");
    ok("assert.compareArray({0: 'a', 1: 'b', length: 2}, ['a', 'b']);");
    ok("assert.compareArray([NaN, -0], [NaN, -0]);");
    fails("assert.compareArray([1], [1, 2]);");
    fails("assert.compareArray([-0], [0]);");
}

#[test]
fn property_helper_include_is_preprocessed() {
    let src = "/*---\nincludes: [assert.js, propertyHelper.js]\n---*/\n\
               var o = {}; \
               Object.defineProperty(o, 'x', {value: 1, writable: true, enumerable: true, configurable: true}); \
               verifyProperty(o, 'x', {value: 1, writable: true, enumerable: true, configurable: true}); \
               verifyEqualTo(o, 'x', 1); \
               verifyWritable(o, 'x'); \
               verifyEnumerable(o, 'x'); \
               verifyConfigurable(o, 'x');";
    ok(src);

    // Without the include the helper names must not exist.
    fails("var o = {}; verifyProperty(o, 'x', {});");
}

#[test]
fn property_helper_detects_descriptor_mismatch() {
    let src = "/*---\nincludes: [assert.js, propertyHelper.js]\n---*/\n\
               var o = {}; \
               Object.defineProperty(o, 'x', {value: 1, writable: false, enumerable: false, configurable: false}); \
               verifyProperty(o, 'x', {value: 1, writable: true});";
    fails(src);
}

#[test]
fn is_constructor_include_is_preprocessed() {
    let src = "/*---\nincludes: [assert.js, isConstructor.js]\n---*/\n\
               assert(isConstructor(Map)); \
               assert(isConstructor(WeakMap)); \
               assert(!isConstructor(Map.prototype.get));";
    ok(src);
}

#[test]
fn host_262_object_is_installed() {
    ok("assert.sameValue(typeof $262, 'object'); \
        assert.sameValue(typeof $262.global, 'object'); \
        assert.sameValue(typeof $262.createRealm, 'function'); \
        assert.sameValue(typeof $262.evalScript, 'function'); \
        assert.sameValue(typeof $262.detachArrayBuffer, 'function');");
}

#[test]
fn host_262_create_realm_exposes_intrinsics() {
    ok("var realm = $262.createRealm(); \
        assert.sameValue(typeof realm.global.Symbol, 'function'); \
        assert.sameValue(realm.global.Symbol.iterator, Symbol.iterator); \
        assert.sameValue(typeof realm.global.globalThis, 'object');");
}

#[test]
fn host_262_eval_script_returns_completion_value() {
    ok("assert.sameValue($262.evalScript('1 + 2'), 3);");
}

#[test]
fn strict_directive_is_preserved_by_prelude() {
    // The generated prelude must not consume the test's directive prologue.
    // (Strict-mode assignments are still an engine-level gap, so only
    // parsing/execution of a strict test is asserted here.)
    ok("'use strict'; assert(true); assert.sameValue(1, 1);");
    ok("\"use strict\"; assert.throws(TypeError, function () { null.x; });");
}
