/*---
description: representative startup benchmark
includes: [assert.js]
---*/
assert.sameValue(1 + 1, 2);
assert.strictEqual("starail".length, 7);
var values = [1, 2, 3];
assert.compareArray(values, [1, 2, 3]);
