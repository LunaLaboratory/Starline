// generator + closure combination
//> 0
//> 10
//> 20
function* g() {
  let x = 0;
  const f = () => x;
  yield f;
  x = 10;
  yield f;
  x = 20;
}
const it = g();
const f = it.next().value;
console.log(f());
it.next();
console.log(f());
it.next();
console.log(f());
