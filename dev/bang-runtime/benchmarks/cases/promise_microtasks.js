var promise = Promise.resolve(0);
for (var i = 0; i < 1000; i++) {
  promise = promise.then(function (value) { return value + 1; });
}
promise.then(function (value) {
  if (value < 0) throw "promise benchmark failed";
});
