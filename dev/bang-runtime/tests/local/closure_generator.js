// generator + closure combination
//> 0
//> 5
function* g() {
  let x = 0;
  const f = () => x;
  yield f;
  x = 5;
  yield f;
}
const it = g();
const f = it.next().value;
console.log(f());
it.next();
console.log(f());
