let x = 0;
function f() { x += 1; }
f(); f();
console.log('plain', x);

let y = 0;
function* g() { y += 1; yield 1; }
[...g()];
console.log('gen', y);

var z = 0;
function* h() { z = z + 1; yield 1; }
[...h()];
console.log('gen-var', z);

let w = 0;
function* k() { w = 7; yield 1; }
[...k()];
console.log('gen-assign', w);
