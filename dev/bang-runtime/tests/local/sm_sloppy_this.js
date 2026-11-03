// sloppy this conversion (regression)
//> true
//> true
//> true
function f() { return this; }
console.log(f() === globalThis);
console.log(f.call(null) === globalThis);
console.log(f.call(undefined) === globalThis);
