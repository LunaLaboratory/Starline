try { throw 1; } catch (e) { console.log('a'); }
try { throw 1; } catch (e) { var foo = 1; console.log(foo); }
console.log('b');
try { console.log('c'); } catch (e) { var bar = 2; }
console.log(bar);
try { throw 1; } catch (e) { var baz = function () { return 7; }; }
console.log(baz());
var o = {foo: function () { return 42;}};
try { throw o; } catch (e) { var q = function () {}; }
console.log(q());
