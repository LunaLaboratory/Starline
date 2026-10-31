// TDZ preserved across yield
//> 1
//> ReferenceError
//> 5
function* g() {
  {
    try {
      yield 1;
      console.log(x);
    } catch (e) {
      console.log(e.name);
    }
    let x = 5;
    yield x;
  }
}
const it = g();
console.log(it.next().value);
console.log(it.next().value);
