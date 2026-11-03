// strict this binding (regression)
//> undefined
//> 42
//> null
function f() { "use strict"; return this; }
console.log(f());
console.log(f.call(42));
console.log(f.call(null));
