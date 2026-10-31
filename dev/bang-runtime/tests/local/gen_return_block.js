// return inside block env
//> 3
//> 13
function* g() {
  {
    let x = 3;
    yield x;
    return x + 10;
  }
}
const it = g();
console.log(it.next().value);
console.log(it.next().value);
