var pattern = /a+b/g;
var text = "xxaaab--aaab--aaab";
var matches = 0;
for (var i = 0; i < 10000; i++) {
  pattern.lastIndex = 0;
  if (pattern.test(text)) matches++;
}
if (matches < 0) throw "regexp benchmark failed";
