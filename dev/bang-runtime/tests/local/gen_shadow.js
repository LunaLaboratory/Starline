// nested block shadow across yield
//> inner1
//> outer1
//> inner2
function* g() {
  let x = "outer1";
  {
    let x = "inner1";
    yield x;
  }
  yield x;
  {
    let x = "inner2";
    yield x;
  }
}
const it = g();
console.log(it.next().value);
console.log(it.next().value);
console.log(it.next().value);
