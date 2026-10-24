var o = {foo: function () { return 42;}};
try {
  throw o;
}
catch (e) {
  var foo = function () {};
}
console.log(foo());
