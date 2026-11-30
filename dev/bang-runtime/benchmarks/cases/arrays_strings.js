var values = [];
for (var i = 0; i < 128; i++) values.push(i);
var sum = 0;
for (var pass = 0; pass < 1500; pass++) {
  for (var i = 0; i < values.length; i++) sum += values[i];
}
var text = "seed";
for (var j = 0; j < 1200; j++) {
  text = text + "ab";
  if (text) sum += text.length;
}
for (var k = 0; k < 20000; k++) sum += "abcdef".indexOf("cd");
if (sum < 0) throw "array/string benchmark failed";
