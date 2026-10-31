// let hoisting TDZ: access before decl -> ReferenceError
//> ReferenceError: Cannot access 'x' before initialization
try { console.log(x); } catch (e) { console.log(e.name + ': ' + e.message); }
let x = 1;
