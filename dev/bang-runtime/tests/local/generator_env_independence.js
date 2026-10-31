// generator frames have independent env
//> 1
//> 2
//> 1
function* g() { let x = 0; while (true) { x = x + 1; yield x; } }
const a = g();
const b = g();
console.log(a.next().value);
console.log(a.next().value);
console.log(b.next().value);
