// strict undeclared assignment ReferenceError (regression)
//> ReferenceError 'x' is not defined
function f() { "use strict"; x = 1; return x; }
try { console.log(f()); }
catch (e) { console.log(e.name, e.message); }
