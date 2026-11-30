function add(a, b) { return a + b; }
function add8(a, b, c, d, e, f, g, h) {
  return a + b + c + d + e + f + g + h;
}
var sum = 0;
for (var i = 0; i < 100000; i++) sum = add(sum, 1);
for (var j = 0; j < 10000; j++) sum = add8(sum, 1, 2, 3, 4, 5, 6, 7);
if (sum < 0) throw "function benchmark failed";
