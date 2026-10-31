// throw into generator preserves block env
//> 1
//> caught 7 boom
//> 7
function* g() {
  {
    let x = 7;
    try {
      yield 1;
    } catch (e) {
      console.log("caught", x, e.message);
    }
    yield x;
  }
}
const it = g();
console.log(it.next().value);
console.log(it.throw(new Error("boom")).value);
