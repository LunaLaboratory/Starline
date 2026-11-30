for (var i = 0; i < 20000; i++) {
  var values = [i, i + 1, i + 2, i + 3];
  var object = { values: values, index: i, flag: true };
}
if (i < 0) throw "gc benchmark failed";
