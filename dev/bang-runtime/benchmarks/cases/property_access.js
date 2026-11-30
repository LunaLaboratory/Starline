var object = { a: 1, b: 2, c: 3, d: 4, e: 5, f: 6, g: 7, h: 8 };
var sum = 0;
for (var i = 0; i < 100000; i++) {
  sum += object.a + object.c + object.e + object.g;
  object.a = i;
  object.h = sum;
}
if (sum < 0) throw "property benchmark failed";
