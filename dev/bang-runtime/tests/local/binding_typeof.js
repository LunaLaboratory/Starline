// typeof undeclared -> "undefined"; typeof TDZ -> ReferenceError
//> undefined
//> ReferenceError: Cannot access 'tdzVar' before initialization
console.log(typeof undeclaredVar);
try { console.log(typeof tdzVar); } catch (e) { console.log(e.name + ": " + e.message); }
let tdzVar = 1;
