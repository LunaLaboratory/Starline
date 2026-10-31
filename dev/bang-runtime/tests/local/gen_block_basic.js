// block-scoped binding accessible across yield
//> 1
//> 2
function* g() {
  {
    let x = 1;
    yield x;
    x = 2;
    yield x;
  }
}
const it = g();
console.log(it.next().value);
console.log(it.next().value);
