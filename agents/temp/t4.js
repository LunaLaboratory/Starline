try { throw 1; } catch (e) { var q = function () { return 3; }; }
console.log(typeof q);
console.log(q());
var o = {foo: function () { return 42;}};
try { throw o; } catch (e) { var r = function () {}; }
console.log(typeof r);
console.log(r());
