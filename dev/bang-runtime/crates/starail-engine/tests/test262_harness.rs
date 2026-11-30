//! Runner-level tests for the Test262 harness prelude and `$262` host object.
//!
//! These exercise the same entry point the shell runner uses
//! (`capi::run_source_test262`), not internal VM helpers, so they also guard
//! the harness preprocessing step itself.

use starail_engine::capi::run_source_test262;
use starail_engine::test262_harness::preprocess;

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
    ok("'use strict'; assert(true); assert.sameValue(1, 1);");
    ok("\"use strict\"; assert.throws(TypeError, function () { null.x; });");
}

#[test]
fn strict_directive_after_frontmatter_is_ahead_of_prelude() {
    // Strict-mode assignment enforcement is an engine-level gap; the runner
    // guarantee is that the original directive stays ahead of the prelude.
    let src = "/*---\ndescription: strict assignment\n---*/\n'use strict';\nassert(true);";
    let out = preprocess(src);
    let marker = out.find("/* starail-engine test262 prelude:").expect("prelude");
    assert!(out.find("'use strict';").unwrap() < marker);
    assert_eq!(out.matches("use strict").count(), 1);
    ok(src);
}

#[test]
fn only_strict_flag_injects_directive_before_prelude() {
    // We assert injection/placement, not strict semantics: unbound assignment
    // in strict mode is still an engine gap (see docs/test262-skip-v2.md).
    let src = "/*---\nflags:\n  - onlyStrict\n---*/\nassert(true);";
    assert!(preprocess(src).starts_with("\"use strict\";\n"));
    ok(src);
    let cr = "/*---\rflags: [onlyStrict]\r---*/\rassert(true);";
    assert!(preprocess(cr).starts_with("\"use strict\";\n"));
    ok(cr);
}

#[test]
fn no_strict_flag_does_not_inject_strict_mode() {
    ok("/*---\nflags: [noStrict]\n---*/\n__amane_sloppy_unbound = 1;");
}

#[test]
fn v2_detach_helper_matches_upstream_name() {
    // Upstream tests call $DETACHBUFFER; the v2 prelude now exposes that name.
    // Real detach semantics (byteLength -> 0) remain an engine gap, so only
    // naming/availability is asserted here.
    let src = "/*---\nincludes: [detachArrayBuffer.js]\n---*/\n\
               assert.sameValue(typeof $DETACHBUFFER, 'function'); \
               assert.sameValue(typeof detachArrayBuffer, 'function');";
    ok(src);
}

#[test]
fn v2_small_harness_helpers_are_embedded() {
    // decimalToHexString.js is vendored but intentionally not embedded: its
    // `>>>=` hits an unhandled UShr arm in the engine. That remains a blocker.
    ok("/*---\nincludes: [fnGlobalObject.js]\n---*/\n\
        assert.sameValue(fnGlobalObject(), globalThis);");
    ok("/*---\nincludes: [nans.js]\n---*/\n\
        assert.sameValue(NaNs.length, 9); assert(NaNs.every(function(v) { return v !== v; }));");
    ok("/*---\nincludes: [compareIterator.js]\n---*/\n\
        assert.compareIterator([1, 2][Symbol.iterator](), [\
          function(v) { assert.sameValue(v, 1); },\
          function(v) { assert.sameValue(v, 2); }\
        ]);");
    ok("/*---\nincludes: [nativeErrors.js]\n---*/\n\
        assert.sameValue(nativeErrors.length, 7); assert(makeNativeError(TypeError) instanceof TypeError);");
}

#[test]
fn v2_atomics_and_proxy_helpers_are_embedded() {
    ok("/*---\nincludes: [testAtomics.js]\n---*/\n\
        var calls = 0; testWithAtomicsOutOfBoundsIndices(function() { calls++; }); assert.sameValue(calls, 7);");
    ok("/*---\nincludes: [proxyTrapsHelper.js]\n---*/\n\
        var traps = allowProxyTraps(); assert.throws(Test262Error, traps.get);");
}

#[test]
fn v2_regexp_helper_is_embedded() {
    ok("/*---\nincludes: [regExpUtils.js]\n---*/\n\
        assert.sameValue(buildString({loneCodePoints: [65], ranges: [[66, 67]]}), 'ABC');");
    // nativeFunctionMatcher.js is vendored but not embedded: the engine does
    // not produce `[native code]` function source text. Explicit blocker.
}

#[test]
fn v2_deep_equal_and_typed_array_helpers_are_embedded() {
    ok("/*---\nincludes: [deepEqual.js]\n---*/\n\
        assert.deepEqual({a: [1, 2]}, {a: [1, 2]});");
    fails("/*---\nincludes: [deepEqual.js]\n---*/\n\
           assert.deepEqual({a: 1}, {a: 2});");
    ok("/*---\nincludes: [testTypedArray.js, byteConversionValues.js]\n---*/\n\
        var calls = 0; testWithTypedArrayConstructors(function(TA) { calls++; }); assert(calls > 0);\
        assert.sameValue(byteConversionValues.values.length, byteConversionValues.expected.Uint8.length);");
}
