// var in nested function does not leak
//> ReferenceError: x is not defined
function f() { var x = 5; }
f();
try { console.log(x); } catch (e) { console.log(e.name + ': ' + e.message); }
