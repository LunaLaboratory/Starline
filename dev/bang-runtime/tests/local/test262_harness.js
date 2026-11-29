/*---
description: Runner-local smoke test for the generated Test262 harness prelude
includes: [assert.js, sta.js, compareArray.js, propertyHelper.js]
---*/

// assert.js / sta.js / compareArray.js surface.
assert(true, "assert");
assert.sameValue(1, 1);
assert.notSameValue(1, 2);
assert.compareArray([1, 2], [1, 2]);
assert(compareArray([1, 2], [1, 2]));
assert.compareArray({ 0: "a", 1: "b", length: 2 }, ["a", "b"]);

// assert.throws (implemented by the JS prelude with try/catch).
var caught = assert.throws(TypeError, function () { null.x; });
assert.sameValue(caught.name, "TypeError");
assert.throws(Test262Error, function () { throw new Test262Error("boom"); });

// propertyHelper.js surface.
var o = {};
Object.defineProperty(o, "x", {
  value: 1, writable: true, enumerable: true, configurable: true
});
verifyProperty(o, "x", {
  value: 1, writable: true, enumerable: true, configurable: true
});
verifyEqualTo(o, "x", 1);
verifyWritable(o, "x");
verifyEnumerable(o, "x");
verifyConfigurable(o, "x");

// $262 host object.
assert.sameValue(typeof $262.global, "object");
var realm = $262.createRealm();
assert.sameValue(realm.global.Symbol.iterator, Symbol.iterator);
assert.sameValue($262.evalScript("1 + 2"), 3);
assert.sameValue(typeof $262.detachArrayBuffer, "function");
