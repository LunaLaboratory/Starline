// separate calls create distinct bindings
//> 1
//> 2
function make(v) {
  let x = v;
  return () => x;
}
const a = make(1);
const b = make(2);
console.log(a());
console.log(b());
