// generator suspend/resume with lexical bindings
//> 0
//> 1
//> 11
function* g() {
    let x = 0;
    yield x;
    x = x + 1;
    yield x;
    x = x + 10;
    yield x;
}
const it = g();
console.log(it.next().value);
console.log(it.next().value);
console.log(it.next().value);
